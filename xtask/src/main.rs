mod docs;
mod gallery;
mod parity;
mod xaml;

use std::{
    env, io,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "Usage:
  cargo xtask check
  cargo xtask docs --check
  cargo xtask docs --write <english-markdown>...
  cargo xtask xaml-import [--check]
  cargo xtask vendor-xaml <microsoft-ui-xaml-checkout>
  cargo xtask icons [--check]
  cargo xtask vendor-gallery <WinUI-Gallery-checkout>
  cargo xtask parity <item-id>... [--theme light|dark|system] [--size WxH] [--keep]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("xtask: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result {
    env::set_current_dir(workspace_root())?;
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] | ["help" | "--help" | "-h"] => println!("{USAGE}"),
        ["check"] => check()?,
        ["docs", "--check"] => docs::check()?,
        ["docs", "--write", paths @ ..] if !paths.is_empty() => docs::write_records(paths)?,
        ["xaml-import"] => xaml::run(false)?,
        ["xaml-import", "--check"] => xaml::run(true)?,
        ["vendor-xaml", upstream] => xaml::vendor(Path::new(upstream))?,
        ["icons"] => gallery::icons(false)?,
        ["icons", "--check"] => gallery::icons(true)?,
        ["vendor-gallery", upstream] => gallery::vendor(Path::new(upstream))?,
        ["parity", rest @ ..] => parity::run(rest)?,
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn workspace_root() -> PathBuf {
    let fallback = Path::new(env!("CARGO_MANIFEST_DIR"));
    match env::current_dir() {
        Ok(cwd) => resolve_workspace_root(&cwd, fallback),
        Err(_) => fallback.join(".."),
    }
}

fn resolve_workspace_root(start: &Path, fallback_manifest_dir: &Path) -> PathBuf {
    if let Some(root) = git_toplevel(start)
        && is_workspace_root(&root)
    {
        return root;
    }
    if let Some(root) = find_workspace_root_ancestors(start) {
        return root;
    }
    fallback_manifest_dir.join("..")
}

fn git_toplevel(dir: &Path) -> Option<PathBuf> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(dir)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    let trimmed = stdout.trim_end_matches(['\r', '\n']);
    if trimmed.is_empty() {
        return None;
    }
    Some(PathBuf::from(trimmed))
}

fn find_workspace_root_ancestors(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| is_workspace_root(dir))
        .map(Path::to_path_buf)
}

fn is_workspace_root(path: &Path) -> bool {
    path.join("Cargo.toml").is_file()
        && path
            .join("third_party")
            .join("microsoft-ui-xaml")
            .join("LICENSE")
            .is_file()
}

fn check() -> Result {
    docs::check()?;
    xaml::run(true)?;
    gallery::icons(true)
}

fn output(program: &str, args: &[&str]) -> Result<String> {
    let result = Command::new(program).args(args).output()?;
    if !result.status.success() {
        return Err(io::Error::other(format!(
            "{program} {} failed ({}): {}",
            args.join(" "),
            result.status,
            String::from_utf8_lossy(&result.stderr).trim()
        ))
        .into());
    }
    Ok(String::from_utf8(result.stdout)?)
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::{Path, PathBuf},
        process::Command,
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::resolve_workspace_root;

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "gpui-winui-xtask-{label}-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            remove_dir_all_force(&self.0);
        }
    }

    #[cfg(windows)]
    #[allow(clippy::permissions_set_readonly_false)]
    fn clear_readonly(path: &Path, metadata: &fs::Metadata) {
        if metadata.permissions().readonly() {
            let mut perms = metadata.permissions();
            perms.set_readonly(false);
            let _ = fs::set_permissions(path, perms);
        }
    }

    #[cfg(not(windows))]
    fn clear_readonly(_path: &Path, _metadata: &fs::Metadata) {}

    fn remove_dir_all_force(path: &Path) {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if let Ok(metadata) = fs::symlink_metadata(&entry_path) {
                    clear_readonly(&entry_path, &metadata);
                    if metadata.is_dir() {
                        remove_dir_all_force(&entry_path);
                    } else {
                        let _ = fs::remove_file(&entry_path);
                    }
                }
            }
        }
        let _ = fs::remove_dir(path);
    }

    fn write_workspace_markers(root: &Path) {
        let vendor = root.join("third_party").join("microsoft-ui-xaml");
        fs::create_dir_all(&vendor).unwrap();
        fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
        fs::write(vendor.join("LICENSE"), "MIT\n").unwrap();
    }

    fn run_git(dir: &Path, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn resolve_workspace_root_uses_git_toplevel_from_subdir() {
        let temp = TempDir::new("git-toplevel");
        let repo = temp.path().join("repo");
        fs::create_dir_all(&repo).unwrap();
        run_git(&repo, &["init", "-q"]);
        write_workspace_markers(&repo);
        let nested = repo.join("crates").join("theme").join("src");
        fs::create_dir_all(&nested).unwrap();

        let fallback = temp.path().join("other").join("xtask");
        let resolved = resolve_workspace_root(&nested, &fallback);
        assert_eq!(
            fs::canonicalize(resolved).unwrap(),
            fs::canonicalize(&repo).unwrap()
        );
    }

    #[test]
    fn resolve_workspace_root_prefers_worktree_over_manifest_fallback() {
        let temp = TempDir::new("git-worktree");
        let main_repo = temp.path().join("main-repo");
        let worktree = temp.path().join("linked-worktree");
        fs::create_dir_all(&main_repo).unwrap();
        run_git(&main_repo, &["init", "-q"]);
        write_workspace_markers(&main_repo);
        run_git(
            &main_repo,
            &["add", "Cargo.toml", "third_party/microsoft-ui-xaml/LICENSE"],
        );
        run_git(
            &main_repo,
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.com",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "-m",
                "init",
            ],
        );
        run_git(
            &main_repo,
            &[
                "worktree",
                "add",
                "-q",
                worktree.to_str().unwrap(),
                "-b",
                "wt-branch",
            ],
        );

        let nested = worktree.join("crates").join("components");
        fs::create_dir_all(&nested).unwrap();
        let compiled_from_main = main_repo.join("xtask");

        let resolved = resolve_workspace_root(&nested, &compiled_from_main);
        assert_eq!(
            fs::canonicalize(resolved).unwrap(),
            fs::canonicalize(&worktree).unwrap()
        );
    }

    #[test]
    fn resolve_workspace_root_walks_ancestors_without_git() {
        let temp = TempDir::new("ancestors");
        let workspace = temp.path().join("workspace");
        write_workspace_markers(&workspace);
        let nested = workspace.join("apps").join("gallery").join("src");
        fs::create_dir_all(&nested).unwrap();

        let fallback = temp.path().join("fallback").join("xtask");
        let resolved = resolve_workspace_root(&nested, &fallback);
        assert_eq!(
            fs::canonicalize(resolved).unwrap(),
            fs::canonicalize(&workspace).unwrap()
        );
    }

    #[test]
    fn resolve_workspace_root_ignores_unrelated_git_repo_and_walks_ancestors() {
        let temp = TempDir::new("unrelated-git");
        let outer_git = temp.path().join("outer");
        fs::create_dir_all(&outer_git).unwrap();
        run_git(&outer_git, &["init", "-q"]);

        let inner_workspace = outer_git.join("nested-workspace");
        write_workspace_markers(&inner_workspace);
        let nested = inner_workspace.join("crates").join("icons");
        fs::create_dir_all(&nested).unwrap();

        let fallback = temp.path().join("fallback").join("xtask");
        let resolved = resolve_workspace_root(&nested, &fallback);
        assert_eq!(
            fs::canonicalize(resolved).unwrap(),
            fs::canonicalize(&inner_workspace).unwrap()
        );
    }

    #[test]
    fn resolve_workspace_root_falls_back_to_manifest_parent() {
        let temp = TempDir::new("fallback");
        let empty = temp.path().join("outside");
        fs::create_dir_all(&empty).unwrap();

        let fallback = temp.path().join("compiled-from").join("xtask");
        let resolved = resolve_workspace_root(&empty, &fallback);
        assert_eq!(resolved, fallback.join(".."));
    }
}
