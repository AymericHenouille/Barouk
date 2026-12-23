use crate::features::config::BaroukConfigManager;

pub trait Resolver {
    fn resolve(self, config_manager: &mut BaroukConfigManager) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;
}
