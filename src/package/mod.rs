pub mod cargo;
pub mod generic;
pub mod gradle;
pub mod maven;
pub mod npm;

pub trait PanPackage {
    fn extract_version(&self) -> anyhow::Result<semver::Version>;
    fn set_version(&mut self, version: &semver::Version) -> anyhow::Result<()>;
    /// Checks the prerequisites of `persist` and `hook_after_rel` without side effects.
    fn preflight(&self) -> anyhow::Result<()> {
        Ok(())
    }
    fn persist(&self) -> anyhow::Result<()>;
    fn hook_after_rel(&self) -> anyhow::Result<()>;
}
