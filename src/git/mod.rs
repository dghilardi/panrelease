use crate::system::FileSystem;
use std::path::Path;

mod cligit;

#[cfg(not(feature = "git2"))]
pub use cligit::GitRepo;

#[cfg(feature = "git2")]
mod libgit;

#[cfg(feature = "git2")]
pub use libgit::GitRepo;

pub(crate) fn find_git_root<F: FileSystem>(path: &Path) -> anyhow::Result<&Path> {
    path.ancestors()
        .find(|dir| {
            let git = dir.join(".git");
            F::is_a_dir(&git) || F::is_a_file(&git)
        })
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Could not find a git repository: no .git file or directory found searching up from {:?}",
                path
            )
        })
}

fn stable_release_tag(tag: &str, template: &str) -> bool {
    crate::project::strict::version_from_tag(tag, template)
        .is_some_and(|version| version.pre.is_empty() && version.build.is_empty())
}
