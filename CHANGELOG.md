# Changelog

All notable changes to this project will be documented in this file.
The format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/).

<!-- next-header -->

## [Unreleased]

### Added

- Respect the `pull.rebase` / `branch.<name>.rebase` git configuration: when the
  local branch has diverged from the remote, `sup` now rebases local commits onto
  the remote instead of merging if rebasing is configured. `sup --continue` and
  `sup --abort` handle an interrupted rebase as well as an interrupted merge.

## [0.2.4] - 2026-10-31

### Fixed

- Build the Debian package binary inside the `debian:12` base so it links
  against that glibc and installs on Debian 12 and newer, fixing the failing
  Debian/APT repository publishing step.

## [0.2.3] - 2026-10-31

### Fixed

- Pin the `cross` linux-gnu build images to an older glibc (Ubuntu 20.04) so the
  released binary links against glibc available in the Debian 12 packaging base,
  fixing the failing Debian/APT repository publishing step.

## [0.2.2] - 2026-10-31

### Fixed

- Only show 'Merged branch' when a merge actually happened.

## [0.2.1] - 2025-07-28

### Changed

- Return exit code 1 when `sup` is interrupted with Ctrl+C, instead of 0.

## [0.2.0] - 2025-07-27

### Added

- Support for `--no-verify` flag to skip pre-commit and pre-push hooks if doing commit and push operations.

## [0.1.9] - 2025-07-27

### Fixed

- Corrected the order of children of "pulled" progress bar.

## [0.1.8] - 2025-07-27

### Fixed

- Keep progress bar final message visible for main steps.

## [0.1.7] - 2025-07-27

### Changed

- Shortened description of command from `--help`.
- Removed steps counter from progress bars, as it was not always showing correct values.

## [0.1.6] - 2025-07-26

### Fixed

- Corrected issue with location of scoop bucket that broken windows installation.

## [0.1.5] - 2025-07-25

### Changed

- When continuing after stash was applied with conflicts and resolved, the stash is now dropped (if confirmed) after optionally committing and pushing changes.

## [0.1.4] - 2025-07-23

### Fixed

- Removed .git/sup.lock file when execution is terminated from Ctrl+C.

### Changed

- Added multiple progress bars for better visibility of operation state.

## [0.1.3] - 2025-07-21

### Fixed

- Corrected a bug when pulling changes was not possible from private repositories due to missing credentials callback.

## [0.1.2] - 2025-07-20

### Fixed

- Corrected wrong printed output when counting completed steps.

## [0.1.1] - 2025-07-20

### Fixed

- Corrected behavior when commit or push fails due to hook error and after fix, state is not empty and blocks further execution.

## [0.1.0] - 2025-07-20

### Changed

- Updated logging messages to use `debug!` instead of `info!` in several places to reduce output verbosity.
- Fancier output.

### Added

- Added support for `--message/-m` flag to commit and push stashed changes with a custom message, including hook support.

### Fixed

- Bug when after pulling changes, merge state was not created.

## [0.0.4] - 2025-07-19

### Fixed

- Fixed a bug where working directory would not contain pulled changes.

## [0.0.3] - 2025-07-19

### Fixed

- Corrected bug when wrong remote spec was used when pulling changes.

### Added

- Added support for showing version information with `--version/-v` flag.

## [0.0.2] - 2025-07-19

### Changed

- Added use of .git/sup.lock to prevent multiple executions from running simultaneously.

## [0.0.1] - 2025-07-19

### Added

- Initial release.
- Basic functionality to stash uncommitted changes, pull from remote, and restore changes.

<!-- next-url -->
[Unreleased]: https://github.com/strowk/sup/compare/v0.2.4...HEAD
[0.2.4]: https://github.com/strowk/sup/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/strowk/sup/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/strowk/sup/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/strowk/sup/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/strowk/sup/compare/v0.1.9...v0.2.0
[0.1.9]: https://github.com/strowk/sup/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/strowk/sup/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/strowk/sup/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/strowk/sup/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/strowk/sup/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/strowk/sup/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/strowk/sup/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/strowk/sup/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/strowk/sup/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/strowk/sup/compare/v0.0.4...v0.1.0
[0.0.4]: https://github.com/strowk/sup/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/strowk/sup/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/strowk/sup/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/strowk/sup/releases/tag/v0.0.1
