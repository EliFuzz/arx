use crate::asr::platform::macos::coreml::run_prediction;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_core_ml::{MLFeatureProvider, MLModel, MLMultiArray};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString};

pub(in crate::asr::asr_engine::phonon::platform::macos) fn predict(
    model: &MLModel,
    inputs: &NSDictionary<NSString, AnyObject>,
) -> Retained<ProtocolObject<dyn MLFeatureProvider>> {
    autoreleasepool(|_| run_prediction(model, inputs))
}

fn ns_number_array_to_vec(arr: &NSArray<NSNumber>) -> Vec<isize> {
    (0..arr.len()).map(|i| arr.objectAtIndex(i).as_isize()).collect()
}

pub(in crate::asr::asr_engine::phonon::platform::macos) fn multi_array_strides(
    array: &MLMultiArray,
) -> Vec<isize> {
    let strides = unsafe { array.strides() };
    ns_number_array_to_vec(&strides)
}

pub(in crate::asr::asr_engine::phonon::platform::macos) fn multi_array_i32_ptr(
    array: &MLMultiArray,
) -> *mut i32 {
    #[allow(deprecated)]
    unsafe {
        array.dataPointer().as_ptr().cast::<i32>()
    }
}

pub(in crate::asr::asr_engine::phonon::platform::macos) fn multi_array_shape(
    array: &MLMultiArray,
) -> Vec<isize> {
    let shape = unsafe { array.shape() };
    ns_number_array_to_vec(&shape)
}
