use std::marker::PhantomData;
use std::path::PathBuf;

use anyhow::{bail, Context};

use crate::package::cargo::CargoPackage;
use crate::package::generic::GenericPackage;
use crate::package::gradle::GradlePackage;
use crate::package::maven::MavenPackage;
use crate::package::npm::NpmPackage;
use crate::package::PanPackage;
use crate::project::config::{PackageManager, ProjectModule};
use crate::runner::CmdRunner;
use crate::system::FileSystem;

pub struct PanModule<F> {
    name: String,
    conf: ProjectModule,
    package: Box<dyn PanPackage>,
    filesystem: PhantomData<F>,
}

impl<F: FileSystem + 'static> PanModule<F> {
    pub fn new(name: String, conf: ProjectModule) -> anyhow::Result<Self> {
        Ok(Self {
            name,
            package: Self::extract_package(&conf)?,
            conf,
            filesystem: PhantomData,
        })
    }

    pub fn detect(path: PathBuf) -> anyhow::Result<Option<Self>> {
        let Some(package_manager) = PackageManager::detect::<F>(&path) else {
            return Ok(None);
        };
        let conf = ProjectModule {
            path,
            main: false,
            package_manager,
            hooks: Default::default(),
        };

        Ok(Some(Self {
            name: String::from("<detected>"),
            package: Self::extract_package(&conf)?,
            conf,
            filesystem: PhantomData,
        }))
    }

    fn extract_package(conf: &ProjectModule) -> anyhow::Result<Box<dyn PanPackage>> {
        Ok(match &conf.package_manager {
            PackageManager::Cargo => Box::new(CargoPackage::<F>::new(conf.path.clone())?),
            PackageManager::Npm => Box::new(NpmPackage::<F>::new(conf.path.clone())?),
            PackageManager::Maven => Box::new(MavenPackage::<F>::new(conf.path.clone())?),
            PackageManager::Gradle => Box::new(GradlePackage::<F>::new(conf.path.clone())?),
            PackageManager::Generic { file, format, version_field } => {
                Box::new(GenericPackage::<F>::new(
                    conf.path.clone(),
                    file,
                    format,
                    version_field,
                )?)
            }
        })
    }

    pub fn extract_version(&self) -> anyhow::Result<semver::Version> {
        self.package.extract_version()
    }

    pub fn prepare(&mut self, version: &semver::Version) -> anyhow::Result<()> {
        self.preflight(version)
            .with_context(|| format!("Cannot prepare module '{}' at {:?}", self.name, self.conf.path))
    }

    fn preflight(&mut self, version: &semver::Version) -> anyhow::Result<()> {
        self.package.preflight()?;
        self.package.set_version(version)?;
        // Secondary manifests can start with project-specific versions.
        // Verify the prepared value, including codecs that may silently skip a field.
        anyhow::ensure!(self.package.extract_version()? == *version, "Could not set version to {version}");
        for (name, full_command) in &self.conf.hooks.after_rel {
            self.hook_runner(name, full_command)?.validate()
                .with_context(|| format!("Cannot run after_rel hook '{name}'"))?;
        }
        Ok(())
    }

    fn hook_runner(&self, name: &str, full_command: &[String]) -> anyhow::Result<CmdRunner> {
        let [command, args @ ..] = full_command else {
            bail!("error reading '{name}' after_rel hook");
        };
        CmdRunner::build(command, args, &self.conf.path)
    }

    pub fn persist(&self) -> anyhow::Result<()> {
        self.package.persist()
    }

    pub fn hook_after_rel(&mut self) -> anyhow::Result<()> {
        self.package.hook_after_rel()?;
        for (name, full_command) in self.conf.hooks.after_rel.iter() {
            crate::cli_io::stdout(&format!("running after_rel hook {name}\n"));
            self.hook_runner(name, full_command)?.run()?;
        }
        Ok(())
    }
}
