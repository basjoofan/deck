use std::process::Command;

fn main() {
    // Populate git commit sha environment variable if git is available
    println!("cargo:rerun-if-changed=./.git/logs/HEAD");
    if let Ok(output) = Command::new("git").args(["rev-parse", "HEAD"]).output()
        && output.status.success()
    {
        let git_commit_sha = String::from_utf8_lossy(&output.stdout);
        let git_commit_sha = git_commit_sha.trim();
        println!("cargo:rustc-env=GIT_COMMIT_SHA={git_commit_sha}");
    }
}
