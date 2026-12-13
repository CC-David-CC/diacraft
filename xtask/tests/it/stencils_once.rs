//! The stencil files of a release are made once. The programs and the web module carry the committed stencil index, and refuse a file that is not the one it names. The generator
//! writes the same files on every system, and the workflows hold it to that: one job of a release makes the files and stops unless they are the index's, every other job takes them from it,
//! and the CI jobs on Windows and macOS write them again and find the committed index.

use crate::deploy_site::{BY_HAND, RELEASE, header, live, step, steps, value};

/// What the job keeps, and where each job that needs the files puts them.
const ARTIFACT: &str = "uses: actions/download-artifact@";

fn position(workflow: &str, job: &str, name: &str) -> usize {
    steps(workflow, job).iter().position(|(n, _)| n == name).unwrap_or_else(|| panic!("{workflow}: the {job} job has no step `{name}`"))
}

/// The steps of a job that take the stencil files, as (the name of the artifact, the folder), in order.
fn taken(workflow: &str, job: &str) -> Vec<(String, String)> {
    steps(workflow, job)
        .iter()
        .filter(|(name, text)| name.starts_with("Take the stencil files") && text.contains(ARTIFACT))
        .map(|(_, text)| (value(text.split("with:").nth(1).unwrap_or_default(), "name"), value(text, "path")))
        .collect()
}

#[test]
fn one_job_of_the_release_makes_the_stencil_files_and_stops_unless_they_are_the_committed_indexs() {
    let runs: Vec<String> = live(RELEASE).into_iter().filter(|line| line.contains("cargo xtask stencils")).collect();
    assert_eq!(runs.len(), 1, "one step of the release makes the stencil files: {runs:?}");
    let header = header(RELEASE, "stencils");
    assert_eq!(value(&header, "needs"), "plan");
    assert_eq!(value(&header, "runs-on"), "ubuntu-22.04", "one system makes them, the one the Linux downloads are built on");
    assert_eq!(value(&step(RELEASE, "stencils", "Write the stencil files"), "run"), "cargo xtask stencils --out stencil-files");
    assert_eq!(value(&step(RELEASE, "stencils", "Hold them to the stencil index"), "run"), "bash packaging/smoke.sh --stencil-files stencil-files");
    let keep = step(RELEASE, "stencils", "Keep the stencil files as an artifact");
    assert_eq!(value(&keep, "path"), "stencil-files");
    assert_eq!(value(&keep, "if-no-files-found"), "error");
    assert!(
        position(RELEASE, "stencils", "Write the stencil files") < position(RELEASE, "stencils", "Hold them to the stencil index")
            && position(RELEASE, "stencils", "Hold them to the stencil index")
                < position(RELEASE, "stencils", "Keep the stencil files as an artifact"),
        "files that are not the index's are kept for no other job"
    );
}

#[test]
fn every_download_holds_the_files_that_job_made_put_beside_the_programs_before_they_are_tried() {
    let artifact = "diacraft-stencils-${{ needs.plan.outputs.name }}".to_owned();
    for (job, build, folders) in [
        ("linux", "Build the app and the command line", vec!["target/${{ matrix.target }}/release/stencils"]),
        ("windows", "Build the app and the command line", vec!["target/${{ matrix.target }}/release/stencils"]),
        (
            "macos",
            "Build the app and the command line for both architectures",
            vec!["target/aarch64-apple-darwin/release/stencils", "target/x86_64-apple-darwin/release/stencils"],
        ),
    ] {
        assert_eq!(value(&header(RELEASE, job), "needs"), "[plan, draft, stencils]", "{job}");
        let wanted: Vec<(String, String)> = folders.iter().map(|folder| (artifact.clone(), (*folder).to_owned())).collect();
        assert_eq!(taken(RELEASE, job), wanted, "{job}");
        let names: Vec<String> = steps(RELEASE, job).into_iter().map(|(name, _)| name).collect();
        let first = names.iter().position(|name| name.starts_with("Take the stencil files")).unwrap();
        assert!(position(RELEASE, job, build) < first && first < position(RELEASE, job, "Smoke test the programs"), "{job}: {names:?}");
    }
}

#[test]
fn the_web_app_is_built_with_the_files_that_job_made_by_the_release_and_by_hand() {
    for (workflow, needs, artifact) in
        [(RELEASE, "[plan, stencils]", "diacraft-stencils-${{ needs.plan.outputs.name }}"), (BY_HAND, "[stencils]", "diacraft-stencils-by-hand")]
    {
        assert_eq!(value(&header(workflow, "site"), "needs"), needs, "{workflow}");
        assert_eq!(value(&header(workflow, "stencils"), "runs-on"), "ubuntu-22.04", "{workflow}");
        assert_eq!(value(&step(workflow, "stencils", "Write the stencil files"), "run"), "cargo xtask stencils --out stencil-files", "{workflow}");
        let keep = step(workflow, "stencils", "Keep the stencil files as an artifact");
        assert_eq!(value(keep.split("with:").nth(1).unwrap(), "name"), artifact, "{workflow}");
        assert_eq!(taken(workflow, "site"), [(artifact.to_owned(), "stencil-files".to_owned())], "{workflow}");
        let build = step(workflow, "site", "Build the web app and make the two sites");
        assert!(value(&build, "run").contains(" --stencils stencil-files "), "{workflow}: {build}");
    }
}

/// Windows and macOS have maths libraries of their own, so these two jobs show what no test on Linux can: that the generator there writes the committed index.
#[test]
fn the_ci_jobs_on_windows_and_macos_stop_when_the_stencil_files_they_write_are_not_the_committed_indexs() {
    const CI: &str = ".github/workflows/ci.yml";
    for job in ["windows", "macos"] {
        assert_eq!(value(&step(CI, job, "Write the stencil files beside the programs"), "run"), "cargo xtask stencils", "{job}");
        assert_eq!(
            value(&step(CI, job, "The stencil index is the committed one"), "run"),
            "git diff --exit-code -- crates/engine/stencil-index",
            "{job}"
        );
        assert_eq!(
            position(CI, job, "The stencil index is the committed one"),
            position(CI, job, "Write the stencil files beside the programs") + 1,
            "{job}: looked at before anything is packed"
        );
    }
}
