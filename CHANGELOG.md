# Changelog

## [0.3.0] - 2026-12-07

### Features
- Keep Cargo.lock in sync: list it in version_files and bundle bumps the project's own entries (#70) (Alexandre Joly)
- Publish logcraft to crates.io with each release: install with cargo install or cargo binstall (#51) (Alexandre Joly)

### Bug Fixes
- Reject a root Cargo.toml whose package and workspace versions disagree, and point inherited member versions at the workspace root (#70) (Alexandre Joly)

## [0.2.0] - 2026-12-07

### Features
- Make the changelog file path configurable (Alexandre Joly)
- Open CHANGELOG.md with a # Changelog file heading (Alexandre Joly)
- Write the next version into listed manifests on bundle (Alexandre Joly)
- Support pyproject.toml as a version file (Alexandre Joly)
- Drop the omit type-definition facet so every pending entry renders (Alexandre Joly)
- Admit MSBuild version files; bundle now rejects invalid versions (Alexandre Joly)
- Add require_author to make an entry's author mandatory (#98) (Alexandre Joly)
- Add `--format json` to `list`, `status`, and `version`. (#99) (Alexandre Joly)
- Add logcraft check to fail an invalid entry or a change that needs an entry and has none (#100) (Alexandre Joly)
- Publish JSON Schemas for entries and config.yml, and link new files to them (#101) (Alexandre Joly)
- Add logcraft agents to print a project's changelog instructions for AGENTS.md (#102) (Alexandre Joly)
- Read .yaml entry files like .yml, and flag a misnamed config.yaml (#109) (Alexandre Joly)
- Publish prebuilt logcraft archives for Linux, macOS and Windows with each GitHub Release (#47) (Alexandre Joly)

### Bug Fixes
- Report the binary name as logcraft in --help and error messages (Alexandre Joly)
- Align the TYPE column in logcraft list output (Alexandre Joly)
- Address version fields by table so a dependency version is never bumped (Alexandre Joly)
- Reject versions with more than one leading v (#84) (Alexandre Joly)
- Stop gen from prompting without a terminal: name every missing flag and default --bump from the type (#97) (Alexandre Joly)
- Read the repo-local git user.name, and never write an empty author (#98) (Alexandre Joly)
- `bundle --format json` no longer deletes entry files and prints only JSON; its entries use `type` and gain `file` and `heading`. (#99) (Alexandre Joly)
- `list` no longer crashes on titles with multi-byte characters. (#99) (Alexandre Joly)
- `version` fails when no entries are pending; `status` and `version` fail on an unparseable current version; an unknown `--format` value is rejected. (#99) (Alexandre Joly)
- bundle, version, status and list fail on an entry file they cannot read instead of skipping it (#109) (Alexandre Joly)

### Chores
- Declare the minimum supported Rust version (1.98) and the crate metadata (#48) (Alexandre Joly)

### Documentation
- Add the MIT LICENSE file (#48) (Alexandre Joly)
