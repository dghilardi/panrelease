use std::marker::PhantomData;
use std::path::PathBuf;
use std::str::FromStr;

use semver::Version;

use crate::package::PanPackage;
use crate::runner::CmdRunner;
use crate::system::FileSystem;

pub struct CargoPackage<F> {
    path: PathBuf,
    doc: toml_edit::DocumentMut,
    filesystem: PhantomData<F>,
}

impl <F: FileSystem> CargoPackage<F> {
    pub fn new(path: PathBuf) -> anyhow::Result<Self> {
        let cargo_str = F::read_string(&path.join("Cargo.toml"))?;
        Ok(Self {
            path,
            doc: cargo_str.parse::<toml_edit::DocumentMut>()?,
            filesystem: PhantomData,
        })
    }

    fn version_field(&self) -> anyhow::Result<&str> {
        let package = self.doc.get("package")
            .and_then(|item| item.as_table_like())
            .ok_or_else(|| anyhow::anyhow!("cannot find [package] table in {:?}", self.path.join("Cargo.toml")))?;
        package.get("version")
            .and_then(|item| item.as_str())
            .ok_or_else(|| anyhow::anyhow!("expected a string [package].version in {:?}", self.path.join("Cargo.toml")))
    }

    fn check_runner(&self) -> anyhow::Result<CmdRunner> {
        CmdRunner::build("cargo", &[String::from("check")], &self.path)
    }
}

impl <F: FileSystem> PanPackage for CargoPackage<F> {
    fn extract_version(&self) -> anyhow::Result<Version> {
        Ok(Version::from_str(self.version_field()?)?)
    }

    fn set_version(&mut self, version: &Version) -> anyhow::Result<()> {
        self.doc["package"]["version"] = toml_edit::value(version.to_string());
        Ok(())
    }

    fn preflight(&self) -> anyhow::Result<()> {
        self.version_field()?;
        self.check_runner()?.validate()
    }

    fn persist(&self) -> anyhow::Result<()> {
        F::write_string(&self.path.join("Cargo.toml"), &self.doc.to_string())?;
        Ok(())
    }

    fn hook_after_rel(&self) -> anyhow::Result<()> {
        self.check_runner()?.run()?;
        Ok(())
    }
}