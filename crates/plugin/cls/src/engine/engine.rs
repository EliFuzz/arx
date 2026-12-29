#[cfg(feature = "plugin-cls_opendecider")]
use crate::engine::opendecider::Opendecider;
use crate::{SystemOneRequest, SystemOneResponse};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::path::Path;

pub trait Cls {
    fn systemone(
        &mut self,
        request: &SystemOneRequest,
    ) -> Result<SystemOneResponse, Box<dyn Error + Send + Sync>>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClsEngine {
    #[cfg(feature = "plugin-cls_opendecider")]
    Opendecider,
}

impl ClsEngine {
    pub fn all() -> &'static [ClsEngine] {
        &[
            #[cfg(feature = "plugin-cls_opendecider")]
            ClsEngine::Opendecider,
        ]
    }

    pub fn create(
        self,
        _base_path: &Path,
    ) -> Option<Result<Box<dyn Cls>, Box<dyn Error + Send + Sync>>> {
        match self {
            #[cfg(feature = "plugin-cls_opendecider")]
            ClsEngine::Opendecider => {
                Some(Opendecider::new(_base_path).map(|engine| Box::new(engine) as Box<dyn Cls>))
            }
        }
    }
}
