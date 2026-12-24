# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [0.2.2](https://github.com/rvben/yoto-cli/compare/v0.2.1...v0.2.2) - 2026-12-25

### Added

- remove a playlist's cover with --remove-cover ([f54f72d](https://github.com/rvben/yoto-cli/commit/f54f72d03580ae5258eef7ff534149caf5a43642))

## [0.2.1](https://github.com/rvben/yoto-cli/compare/v0.2.0...v0.2.1) - 2026-12-24

### Added

- **upload**: add bounded parallel uploads and transcode progress ([8442426](https://github.com/rvben/yoto-cli/commit/84424260a93dfaa065b2c70f7b8e35e149e62c07))

### Fixed

- **upload**: keep a playlist's details and cover on --replace ([13b2613](https://github.com/rvben/yoto-cli/commit/13b26131fd346b95f5135c4dc1f46636eef57f66))
- **deps**: remediate vulnerable dependencies with upd (#2) ([5c1aa69](https://github.com/rvben/yoto-cli/commit/5c1aa69b6bdcbce5aca7427d372c7bc928664f89))

## [0.2.0](https://github.com/rvben/yoto-cli/compare/v0.1.1...v0.2.0) - 2026-10-26

### Added

- **metadata**: accept several authors and narrators ([1cb765e](https://github.com/rvben/yoto-cli/commit/1cb765ea55f1afe4b1f958237ad0a8763763aacd))
- **content**: edit playlists in place ([36cfd6c](https://github.com/rvben/yoto-cli/commit/36cfd6c902afe8a83e730678b16ed415850aebdb))
- **upload**: accept more formats, chapters of several tracks and metadata ([6df9834](https://github.com/rvben/yoto-cli/commit/6df9834461ad6fc5b2318b39c4f5e918f9445fb8))

### Fixed

- **upload**: say 1 track and 1 chapter in the summaries ([c939405](https://github.com/rvben/yoto-cli/commit/c939405026cf34f7a6ddef0d794053237be0d580))
- **upload**: stop waiting when Yoto reports a failed transcode ([deb2fd6](https://github.com/rvben/yoto-cli/commit/deb2fd6e4708a71975a6fbf90065a35e60cdf8af))
- **upload**: order files by number value and find cover and icons in any case ([6fec4eb](https://github.com/rvben/yoto-cli/commit/6fec4ebbfafa2d763d0a5eeacbb77bc7b1f2c43e))
- **upload**: check the playlist size again after transcoding ([14bfeb1](https://github.com/rvben/yoto-cli/commit/14bfeb1159863e20b80a5549b5be27081d48749d))

## [0.1.1](https://github.com/rvben/yoto-cli/compare/v0.1.0...v0.1.1) - 2026-10-25

### Added

- publish Windows binaries and wheels ([f0f8223](https://github.com/rvben/yoto-cli/commit/f0f8223310dea934a6d4fa6d5a45379c9f1cb534))

### Fixed

- share the keychain lock between processes with other config dirs ([1007a89](https://github.com/rvben/yoto-cli/commit/1007a895356e11ef335509da72a81a10d223f986))
- tell every keychain save apart and never fail one on cleanup ([e3a1880](https://github.com/rvben/yoto-cli/commit/e3a1880d0092f291804fcd56febf1bfddadfd186))
- keep a split sign-in in a fixed set of keychain entries ([76677ae](https://github.com/rvben/yoto-cli/commit/76677ae578c5b73c9bdd5fd7308b488d4dbae37b))
- remove the keychain parts an interrupted save leaves behind ([db33d30](https://github.com/rvben/yoto-cli/commit/db33d30bf9bde63f077414a562ba6e9d34bb0fc6))
- read a split sign-in while another process replaces it ([37d9ef4](https://github.com/rvben/yoto-cli/commit/37d9ef46ba75000539cad1c62e4917d6a8e765c1))
- report a token response cut off mid-body as a network error ([3d91b95](https://github.com/rvben/yoto-cli/commit/3d91b952272205827f4c6ee0e2ed3fdea1a8bbe5))
- store a sign-in longer than one Windows Credential Manager entry ([1a9a836](https://github.com/rvben/yoto-cli/commit/1a9a836148ffed26efe7a013f0e40a8e28123b3d))
- bound the sign-in renewal during a transcode wait by its deadline ([8201b63](https://github.com/rvben/yoto-cli/commit/8201b639c74c2b363679d8f65ec559e2b158ed0e))

## [0.1.0] - 2026-10-25

### Added

- manage Yoto playlists and upload audio with covers and chapter icons ([cf45223](https://github.com/rvben/yoto-cli/commit/cf4522347260c65792e301d8552b942a9bfb67ba))
