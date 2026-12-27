use crate::tts::engine::paradee::platform::models::{ModelInput, ModelOutput, Tensor};
use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_core_ml::{
    MLComputeUnits, MLDictionaryFeatureProvider, MLFeatureProvider, MLFeatureValue, MLModel,
    MLModelConfiguration, MLMultiArray, MLMultiArrayDataType,
};
use objc2_foundation::{NSArray, NSDictionary, NSInteger, NSNumber, NSString, NSURL};
use std::cell::RefCell;
use std::error::Error;
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{NonNull, copy_nonoverlapping};

pub struct Model(Retained<MLModel>);

unsafe impl Send for Model {}
unsafe impl Sync for Model {}

impl Model {
    pub fn load(directory: &Path, name: &str) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let path = directory.join(format!("{name}.mlmodelc"));
        let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
        let configuration = unsafe { MLModelConfiguration::new() };
        unsafe { configuration.setComputeUnits(MLComputeUnits::CPUOnly) };
        unsafe { MLModel::modelWithContentsOfURL_configuration_error(&url, &configuration) }
            .map(Self)
            .map_err(|_| "Failed to load model".into())
    }

    pub fn predict(
        &self,
        inputs: &[ModelInput<'_>],
        (name, destination): ModelOutput<'_>,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        autoreleasepool(|_| {
            let (names, values) = inputs
                .iter()
                .map(|(name, shape, values)| {
                    let array = match values {
                        Tensor::Int32(values) => tensor(values, shape, MLMultiArrayDataType::Int32),
                        Tensor::Float32(values) => {
                            tensor(values, shape, MLMultiArrayDataType::Float32)
                        }
                    }?;
                    Ok((NSString::from_str(name), unsafe {
                        MLFeatureValue::featureValueWithMultiArray(&array)
                    }))
                })
                .collect::<Result<(Vec<_>, Vec<_>), Box<dyn Error + Send + Sync>>>()?;
            let keys: Vec<&NSString> = names.iter().map(|name| &**name).collect();
            let objects: Vec<&AnyObject> = values.iter().map(|value| value.as_ref()).collect();
            let provider = unsafe {
                MLDictionaryFeatureProvider::initWithDictionary_error(
                    objc2::AnyThread::alloc(),
                    &NSDictionary::from_slices(&keys, &objects),
                )
            }
            .map_err(|error| error.to_string())?;
            let result = unsafe {
                self.0.predictionFromFeatures_error(ProtocolObject::from_ref(&*provider))
            }
            .map_err(|error| error.to_string())?;
            match destination {
                Tensor::Int32(values) => {
                    *values = output(&result, name, MLMultiArrayDataType::Int32)?;
                }
                Tensor::Float32(values) => {
                    *values = output(&result, name, MLMultiArrayDataType::Float32)?;
                }
            }
            Ok(())
        })
    }
}

fn tensor<T: Copy>(
    values: &[T],
    shape: &[usize],
    data_type: MLMultiArrayDataType,
) -> Result<Retained<MLMultiArray>, Box<dyn Error + Send + Sync>> {
    let dimensions: Vec<_> = shape.iter().map(|&size| NSNumber::new_usize(size)).collect();
    let array = unsafe {
        MLMultiArray::initWithShape_dataType_error(
            objc2::AnyThread::alloc(),
            &NSArray::from_retained_slice(&dimensions),
            data_type,
        )
    }
    .map_err(|error| error.to_string())?;
    let source = values.as_ptr();
    let length = size_of_val(values);
    let fill = RcBlock::new(
        move |bytes: NonNull<c_void>, size: NSInteger, _: NonNull<NSArray<NSNumber>>| unsafe {
            copy_nonoverlapping(
                source.cast::<u8>(),
                bytes.as_ptr().cast(),
                length.min(size as usize),
            );
        },
    );
    unsafe { array.getMutableBytesWithHandler(&fill) };
    Ok(array)
}

fn output<T: Copy + Default>(
    provider: &ProtocolObject<dyn MLFeatureProvider>,
    name: &str,
    data_type: MLMultiArrayDataType,
) -> Result<Vec<T>, Box<dyn Error + Send + Sync>> {
    let array = unsafe { provider.featureValueForName(&NSString::from_str(name)) }
        .and_then(|value| unsafe { value.multiArrayValue() })
        .filter(|array| unsafe { array.dataType() } == data_type)
        .ok_or_else(|| format!("missing or mistyped model output '{name}'"))?;
    let shape: Vec<usize> = unsafe { array.shape() }.iter().map(|size| size.as_usize()).collect();
    let strides: Vec<usize> =
        unsafe { array.strides() }.iter().map(|size| size.as_usize()).collect();
    let count: usize = shape.iter().product();
    let width = shape.last().copied().unwrap_or(1).max(1);
    let step = strides.last().copied().unwrap_or(1);
    let values = RefCell::new(vec![T::default(); count]);
    let copy = RcBlock::new(|bytes: NonNull<c_void>, _: NSInteger| {
        let source = bytes.as_ptr().cast::<T>();
        for (row, target) in values.borrow_mut().chunks_mut(width).enumerate() {
            let mut remaining = row;
            let mut base = 0;
            for axis in (0..shape.len().saturating_sub(1)).rev() {
                base += remaining % shape[axis] * strides[axis];
                remaining /= shape[axis];
            }
            for (column, value) in target.iter_mut().enumerate() {
                *value = unsafe { *source.add(base + column * step) };
            }
        }
    });
    unsafe { array.getBytesWithHandler(&copy) };
    drop(copy);
    Ok(values.into_inner())
}
