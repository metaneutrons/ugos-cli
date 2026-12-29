# Changelog

## [0.29.1](https://github.com/metaneutrons/ugos-cli/compare/v0.29.0...v0.29.1) (2026-12-29)


### Bug Fixes

* **deps:** update the Rust dependencies ([#182](https://github.com/metaneutrons/ugos-cli/issues/182)) ([950ba43](https://github.com/metaneutrons/ugos-cli/commit/950ba43d0f6352dbf5edc58b2d19a7d14a761407))

## [0.29.0](https://github.com/metaneutrons/ugos-cli/compare/v0.28.0...v0.29.0) (2026-12-11)


### Features

* **docker:** import an image from a registry onto the NAS ([#175](https://github.com/metaneutrons/ugos-cli/issues/175)) ([5795c61](https://github.com/metaneutrons/ugos-cli/commit/5795c615ed3c6cb29b732fa6f56cd848e6e65590))


### Bug Fixes

* **docker:** delete images the way the web UI does ([#174](https://github.com/metaneutrons/ugos-cli/issues/174)) ([e99461a](https://github.com/metaneutrons/ugos-cli/commit/e99461a7569f5a7cd1875237e29109056da0fc2c))
* **files:** upload large files in pieces ([#172](https://github.com/metaneutrons/ugos-cli/issues/172)) ([7c31db4](https://github.com/metaneutrons/ugos-cli/commit/7c31db4aa9a8d03d9f41ec28b434ae2daa7f30b3))

## [0.28.0](https://github.com/metaneutrons/ugos-cli/compare/v0.27.1...v0.28.0) (2026-12-09)


### Features

* **cli:** switch on the second factor of the own account ([#171](https://github.com/metaneutrons/ugos-cli/issues/171)) ([968b473](https://github.com/metaneutrons/ugos-cli/commit/968b473a9c4007d4567600458eb3c091de8619ab))


### Bug Fixes

* **deps:** update rsa to 0.10 and drop the Marvin advisory ignore ([#169](https://github.com/metaneutrons/ugos-cli/issues/169)) ([5072d3e](https://github.com/metaneutrons/ugos-cli/commit/5072d3e2db48478903bdf984c51a2c0312b27e55))

## [0.27.1](https://github.com/metaneutrons/ugos-cli/compare/v0.27.0...v0.27.1) (2026-11-28)


### Bug Fixes

* **docker:** accept fractional cpu limits in container details ([#161](https://github.com/metaneutrons/ugos-cli/issues/161)) ([90bbd18](https://github.com/metaneutrons/ugos-cli/commit/90bbd18e53cc2c150a0dd19df7d6289aaac3abea))

## [0.27.0](https://github.com/metaneutrons/ugos-cli/compare/v0.26.0...v0.27.0) (2026-11-25)


### Features

* **cli:** import and rotate UGOS HTTPS certificates ([#159](https://github.com/metaneutrons/ugos-cli/issues/159)) ([b93301e](https://github.com/metaneutrons/ugos-cli/commit/b93301e529d186441bfe21c08126618c6cb75306))

## [0.26.0](https://github.com/metaneutrons/ugos-cli/compare/v0.25.0...v0.26.0) (2026-11-25)


### Features

* **cli:** read download URLs from stdin ([#157](https://github.com/metaneutrons/ugos-cli/issues/157)) ([c2a70c3](https://github.com/metaneutrons/ugos-cli/commit/c2a70c39213ece584383dc355d827f4265d8321c))

## [0.25.0](https://github.com/metaneutrons/ugos-cli/compare/v0.24.0...v0.25.0) (2026-11-16)


### Features

* **cli:** warn about Docker networks that can shadow other networks ([#151](https://github.com/metaneutrons/ugos-cli/issues/151)) ([4b9d6fc](https://github.com/metaneutrons/ugos-cli/commit/4b9d6fc8807f62b685b3ed40ef0ffcd8758a35bd))

## [0.24.0](https://github.com/metaneutrons/ugos-cli/compare/v0.23.0...v0.24.0) (2026-11-13)


### Features

* **cli:** follow container logs and read the logs of compose projects ([#145](https://github.com/metaneutrons/ugos-cli/issues/145)) ([9badb47](https://github.com/metaneutrons/ugos-cli/commit/9badb4759334105a0477daa5462303eb5cb73e86))
* **cli:** run commands in containers and open a shell, list and end terminals ([#146](https://github.com/metaneutrons/ugos-cli/issues/146)) ([1e8ec1a](https://github.com/metaneutrons/ugos-cli/commit/1e8ec1aff55001bd124fbd9e53c331c5593a2450))
* **cli:** show container logs, the Docker app's log and live figures of containers ([#140](https://github.com/metaneutrons/ugos-cli/issues/140)) ([ca91590](https://github.com/metaneutrons/ugos-cli/commit/ca91590136a0408bf1f61a395b59fb5fd3fbfc47))
* **cli:** show Docker networks and image updates, and change the update settings ([#144](https://github.com/metaneutrons/ugos-cli/issues/144)) ([544e4b9](https://github.com/metaneutrons/ugos-cli/commit/544e4b95980512f40405b95217d2e1581a580a78))
* **cli:** show which containers use each local image ([#147](https://github.com/metaneutrons/ugos-cli/issues/147)) ([49b6c64](https://github.com/metaneutrons/ugos-cli/commit/49b6c64e0d5371a870a76785ddd711ea33b059bb))


### Bug Fixes

* **deps:** update rmcp to 3.10 for RUSTSEC-2026-0462 ([#141](https://github.com/metaneutrons/ugos-cli/issues/141)) ([bff9446](https://github.com/metaneutrons/ugos-cli/commit/bff94462f7a42db2cf171adcc3bbca1afafeba75))

## [0.23.0](https://github.com/metaneutrons/ugos-cli/compare/v0.22.0...v0.23.0) (2026-11-08)


### Features

* **cli:** manage file versions, their history and deleted files ([#132](https://github.com/metaneutrons/ugos-cli/issues/132)) ([dad75f0](https://github.com/metaneutrons/ugos-cli/commit/dad75f0354b96236e589446fd7cdc990059c4039))
* **cli:** manage firmware updates, configuration backup, resets, about and thumbnails ([#129](https://github.com/metaneutrons/ugos-cli/issues/129)) ([faf477a](https://github.com/metaneutrons/ugos-cli/commit/faf477abdb48e1e9bcbfb321b5859174088490a1))
* **cli:** manage groups, share permissions and quotas of accounts ([#134](https://github.com/metaneutrons/ugos-cli/issues/134)) ([4a03414](https://github.com/metaneutrons/ugos-cli/commit/4a034149f57aa422e61562d1bff46108fb85d307))
* **cli:** manage hardware, power, time, language and terminal settings ([#127](https://github.com/metaneutrons/ugos-cli/issues/127)) ([a28641f](https://github.com/metaneutrons/ugos-cli/commit/a28641f849abf2ed6e0035dbd0ca3e2dbec6936e))
* **cli:** manage iSCSI targets, LUNs, groups and the setting of the SAN Manager ([#130](https://github.com/metaneutrons/ugos-cli/issues/130)) ([65f862d](https://github.com/metaneutrons/ugos-cli/commit/65f862d1afe0bf0733df42b76d892176a697b83a))
* **cli:** manage password policies, two-factor, avatars, invitations and imports of accounts ([#135](https://github.com/metaneutrons/ugos-cli/issues/135)) ([a1f652d](https://github.com/metaneutrons/ugos-cli/commit/a1f652df1cfccdb3ee1ba1cf2c5b9837f7a604d7))
* **cli:** manage the file services SMB, FTP, NFS, rsync and WebDAV ([#128](https://github.com/metaneutrons/ugos-cli/issues/128)) ([b1ca355](https://github.com/metaneutrons/ugos-cli/commit/b1ca3555dc773c6d80ede2438b9e4f8f16a78fdc))
* **cli:** manage the Log Center: archive policy, notifications, clearing and export ([#133](https://github.com/metaneutrons/ugos-cli/issues/133)) ([9bba3fc](https://github.com/metaneutrons/ugos-cli/commit/9bba3fc53d6e647cfc7fc69f4876b1a93df82f22))
* **cli:** manage the network settings of the NAS ([#126](https://github.com/metaneutrons/ugos-cli/issues/126)) ([f402c85](https://github.com/metaneutrons/ugos-cli/commit/f402c85990b12682fab37cb83cabf3e352dac8de))
* **cli:** manage the recycle bins and their cleanup plans ([#131](https://github.com/metaneutrons/ugos-cli/issues/131)) ([2b409b9](https://github.com/metaneutrons/ugos-cli/commit/2b409b9705c1f47c09ca49f4994cb9f38ab6546a))
* **cli:** read the Storage Manager: pools, volumes and disks ([#124](https://github.com/metaneutrons/ugos-cli/issues/124)) ([955b70d](https://github.com/metaneutrons/ugos-cli/commit/955b70d79554a09e54c239d0b021a6979dfd5fd3))

## [0.22.0](https://github.com/metaneutrons/ugos-cli/compare/v0.21.0...v0.22.0) (2026-11-07)


### ⚠ BREAKING CHANGES

* **client:** mark UgosError non_exhaustive, and add a sealed password check ([#122](https://github.com/metaneutrons/ugos-cli/issues/122)).
  `UgosError` is `#[non_exhaustive]` now: a `match` on it needs a wildcard arm. Later variants will not break anyone.

### Features

* **client:** mark UgosError non_exhaustive, and add a sealed password check ([#122](https://github.com/metaneutrons/ugos-cli/issues/122)) ([ef50219](https://github.com/metaneutrons/ugos-cli/commit/ef502190f916f81be1c62f434c13ec0ff897cc61))

## [0.21.0](https://github.com/metaneutrons/ugos-cli/compare/v0.20.0...v0.21.0) (2026-11-07)


### ⚠ BREAKING CHANGES

* **mcp:** tools for shared folders, user accounts and groups ([#120](https://github.com/metaneutrons/ugos-cli/issues/120)).
  `UgosError` has two new variants, `Refused` and `NeedsForce`. Code that matches it exhaustively needs a wildcard arm.

### Features

* **mcp:** tools for shared folders, user accounts and groups ([#120](https://github.com/metaneutrons/ugos-cli/issues/120)) ([e040b84](https://github.com/metaneutrons/ugos-cli/commit/e040b84077175679b03a86c33579756e460c5209))

## [0.20.0](https://github.com/metaneutrons/ugos-cli/compare/v0.19.0...v0.20.0) (2026-11-07)


### Features

* **cli:** user expiry dates, a home folder guard on delete, and group list ([#118](https://github.com/metaneutrons/ugos-cli/issues/118)) ([28a6fdf](https://github.com/metaneutrons/ugos-cli/commit/28a6fdffa727a5b861e41e1fee992d58ed6044c6))

## [0.19.0](https://github.com/metaneutrons/ugos-cli/compare/v0.18.0...v0.19.0) (2026-11-07)


### Features

* **cli:** create, update and delete user accounts ([#116](https://github.com/metaneutrons/ugos-cli/issues/116)) ([1d838fa](https://github.com/metaneutrons/ugos-cli/commit/1d838fa079ba280c89f9e507c249de9250e6febc))

## [0.18.0](https://github.com/metaneutrons/ugos-cli/compare/v0.17.0...v0.18.0) (2026-11-07)


### Features

* **cli:** shared folders and the SMB service ([#113](https://github.com/metaneutrons/ugos-cli/issues/113)) ([3393231](https://github.com/metaneutrons/ugos-cli/commit/3393231189f8151b2c4da956f85bbe8287003778))

## [0.17.0](https://github.com/metaneutrons/ugos-cli/compare/v0.16.1...v0.17.0) (2026-11-05)


### ⚠ BREAKING CHANGES

* **auth:** ugos_client::Credentials has the new fields otp and otp_secret, so struct literals need them; UgosError::TwoFactorUnsupported is removed in favour of UgosError::OtpRequired.

### Features

* **auth:** support two-factor (TOTP) login ([#90](https://github.com/metaneutrons/ugos-cli/issues/90)) ([b7f2ee4](https://github.com/metaneutrons/ugos-cli/commit/b7f2ee42b4518ddd08a2b509d3e02180dab44bcd)). Not yet confirmed against a live NAS with two-factor authentication, see [#89](https://github.com/metaneutrons/ugos-cli/issues/89)
* **cli:** read the password from stdin, and warn about --password ([#111](https://github.com/metaneutrons/ugos-cli/issues/111)) ([15bb8fa](https://github.com/metaneutrons/ugos-cli/commit/15bb8fa2d3b5e1ae35b7d04d3cebaad4a798abe7))

## [0.16.1](https://github.com/metaneutrons/ugos-cli/compare/v0.16.0...v0.16.1) (2026-11-04)


### Bug Fixes

* **release:** wait for the tap gate check ([#108](https://github.com/metaneutrons/ugos-cli/issues/108)) ([7ed74ec](https://github.com/metaneutrons/ugos-cli/commit/7ed74ecd491d5b9c6775b9f8087b7eed59fcd14f))

## [0.16.0](https://github.com/metaneutrons/ugos-cli/compare/v0.15.0...v0.16.0) (2026-11-03)


### Features

* **docker:** add project-update to recreate a compose project ([#106](https://github.com/metaneutrons/ugos-cli/issues/106)) ([4e929e4](https://github.com/metaneutrons/ugos-cli/commit/4e929e43e1e03fee5727d664669ba465f4a89329))
* **docker:** store registry credentials with mirror-add ([#104](https://github.com/metaneutrons/ugos-cli/issues/104)) ([f8fed83](https://github.com/metaneutrons/ugos-cli/commit/f8fed83b0b51a06410cee94cd67ae4fa989036ae))


### Bug Fixes

* **docker:** send the pull tag as version ([#105](https://github.com/metaneutrons/ugos-cli/issues/105)) ([729170b](https://github.com/metaneutrons/ugos-cli/commit/729170b0fd499830ebff26847f8cd019fcbc28d5))

## [0.15.0](https://github.com/metaneutrons/ugos-cli/compare/v0.14.3...v0.15.0) (2026-11-01)


### Features

* **cli:** an agent skill for AI tools, installed on request ([#96](https://github.com/metaneutrons/ugos-cli/issues/96)) ([a98011b](https://github.com/metaneutrons/ugos-cli/commit/a98011b302149eb67b22d39fec4d1a3ee04bdc56))


### Bug Fixes

* **auth:** send otp=true on login and report unsupported 2FA ([#98](https://github.com/metaneutrons/ugos-cli/issues/98)) ([d7ad125](https://github.com/metaneutrons/ugos-cli/commit/d7ad1257730796d88565e1a5e9ae6cbae0b50aa4))
* **download:** accept a fractional progress in the download list ([#99](https://github.com/metaneutrons/ugos-cli/issues/99)) ([467b24a](https://github.com/metaneutrons/ugos-cli/commit/467b24a71bb217b3aea4b212aee48e6db0a6db40))

## [0.14.3](https://github.com/metaneutrons/ugos-cli/compare/v0.14.2...v0.14.3) (2026-09-08)


### Dependencies

* **client:** aes-gcm 0.11, and the nonce construction it needs ([#75](https://github.com/metaneutrons/ugos-cli/issues/75)) ([9a6735d](https://github.com/metaneutrons/ugos-cli/commit/9a6735dc)). The wire format is unchanged: twelve bytes of IV, the payload, sixteen bytes of tag. The decrypting side now rejects a wrong nonce length with an error instead of panicking.


### Reverts

* the merge_group trigger, because this repository cannot have a queue ([#77](https://github.com/metaneutrons/ugos-cli/issues/77)) ([600e736](https://github.com/metaneutrons/ugos-cli/commit/600e736824297ce1dc69ffc760729966ba7159cb))

## [0.14.2](https://github.com/metaneutrons/ugos-cli/compare/v0.14.1...v0.14.2) (2026-09-06)


### Bug Fixes

* **client:** ship the licence and fix what docs.rs would render wrong ([#67](https://github.com/metaneutrons/ugos-cli/issues/67)) ([be4f27a](https://github.com/metaneutrons/ugos-cli/commit/be4f27aff878ecfcef12e7c13423f63dfacd4e88))

## [0.14.1](https://github.com/metaneutrons/ugos-cli/compare/v0.14.0...v0.14.1) (2026-09-06)


### Bug Fixes

* **release:** give the .deb a control member every tool can read ([#65](https://github.com/metaneutrons/ugos-cli/issues/65)) ([2873a27](https://github.com/metaneutrons/ugos-cli/commit/2873a27dcbe5939c45963f06d864da3c808a464d))

## [0.14.0](https://github.com/metaneutrons/ugos-cli/compare/v0.13.2...v0.14.0) (2026-09-06)


### ⚠ BREAKING CHANGES

* **client:** say that UgosError is non-exhaustive ([#64](https://github.com/metaneutrons/ugos-cli/issues/64))

### Bug Fixes

* **client:** the ten findings from the code audit ([#63](https://github.com/metaneutrons/ugos-cli/issues/63)) ([d2fc679](https://github.com/metaneutrons/ugos-cli/commit/d2fc679716261a693609db2ab0ae78d1b42822fd))
* **release:** APT nach dem promote, und den Index wie ein Client lesen ([#60](https://github.com/metaneutrons/ugos-cli/issues/60)) ([17f9be2](https://github.com/metaneutrons/ugos-cli/commit/17f9be24d5d2bdf46a15714db0024e1fe198c472))
* **release:** the APT job needs a status function, or it inherits a skip ([#62](https://github.com/metaneutrons/ugos-cli/issues/62)) ([cb06dd9](https://github.com/metaneutrons/ugos-cli/commit/cb06dd9ea9d65f12ad347279c263b33fe578743d))


### Documentation

* **client:** say that UgosError is non-exhaustive ([#64](https://github.com/metaneutrons/ugos-cli/issues/64)) ([158344c](https://github.com/metaneutrons/ugos-cli/commit/158344cd842e7cc682c72b60d7b194cacabcf13c))

## [0.13.2](https://github.com/metaneutrons/ugos-cli/compare/v0.13.1...v0.13.2) (2026-09-05)


### Bug Fixes

* **release:** ship the upstream binaries unmodified, and allow a resume ([#56](https://github.com/metaneutrons/ugos-cli/issues/56)) ([5900750](https://github.com/metaneutrons/ugos-cli/commit/5900750c52b73a8285d7ce1c313fe31532b7faf5))
* **release:** upload by tag, not by whatever ref the run is on ([#58](https://github.com/metaneutrons/ugos-cli/issues/58)) ([7cdc703](https://github.com/metaneutrons/ugos-cli/commit/7cdc703dcb5d1109465ad090a24dbf44d1bbefc5))

## [0.13.1](https://github.com/metaneutrons/ugos-cli/compare/v0.13.0...v0.13.1) (2026-09-05)


### Bug Fixes

* **release:** compare the SRCINFO version without a grep dialect ([#54](https://github.com/metaneutrons/ugos-cli/issues/54)) ([666fcbc](https://github.com/metaneutrons/ugos-cli/commit/666fcbcf1af7c77a13f78acabfc46489f40b1c7b))

## [0.13.0](https://github.com/metaneutrons/ugos-cli/compare/v0.12.0...v0.13.0) (2026-09-05)


### Features

* **release:** publish to the tap through the App, not a PAT ([#53](https://github.com/metaneutrons/ugos-cli/issues/53)) ([8ea82fe](https://github.com/metaneutrons/ugos-cli/commit/8ea82fe4172435d26a436313c2a2cccac49b0c4c))
* **release:** reach the archive through an App, and read the AUR back ([#51](https://github.com/metaneutrons/ugos-cli/issues/51)) ([66445b1](https://github.com/metaneutrons/ugos-cli/commit/66445b178f415078ddc02a5d3d2a5df9414bda62))

## [0.12.0](https://github.com/metaneutrons/ugos-cli/compare/v0.11.2...v0.12.0) (2026-09-05)


### Features

* **release:** attest the packages and let the archive publish them ([#46](https://github.com/metaneutrons/ugos-cli/issues/46)) ([00b0d59](https://github.com/metaneutrons/ugos-cli/commit/00b0d599356886f0f677ce8fbe8ce9ac6a7eb548))
* **release:** complete the hardened profile ([#48](https://github.com/metaneutrons/ugos-cli/issues/48)) ([0da62fc](https://github.com/metaneutrons/ugos-cli/commit/0da62fcf6b9e79b16ec1db3590b4c028e3ac87f6))


### Bug Fixes

* **mcp:** name the server, not the library it is built on ([#43](https://github.com/metaneutrons/ugos-cli/issues/43)) ([d77bba4](https://github.com/metaneutrons/ugos-cli/commit/d77bba41da43d21c62346ca5751a60a316fd71b1))
* **release:** raise the caller's permission ceiling ([#49](https://github.com/metaneutrons/ugos-cli/issues/49)) ([31dc6bf](https://github.com/metaneutrons/ugos-cli/commit/31dc6bfd82d9fa15c86bb6cee20c43cf2d90dc2a))

## [0.11.2](https://github.com/metaneutrons/ugos-cli/compare/v0.11.1...v0.11.2) (2026-09-03)


### Bug Fixes

* **release:** stop requiring a secret the caller cannot pass ([#40](https://github.com/metaneutrons/ugos-cli/issues/40)) ([ade5940](https://github.com/metaneutrons/ugos-cli/commit/ade59404e548f655700bd0fea512cc186b84c574))

## [0.11.1](https://github.com/metaneutrons/ugos-cli/compare/v0.11.0...v0.11.1) (2026-09-03)


### Bug Fixes

* **release:** add the cross targets to the pinned toolchain ([#38](https://github.com/metaneutrons/ugos-cli/issues/38)) ([82d6aad](https://github.com/metaneutrons/ugos-cli/commit/82d6aad39691d4a53de7c7534101c1299355279a))
* **release:** keep the channel decision off stdout ([#36](https://github.com/metaneutrons/ugos-cli/issues/36)) ([5a82709](https://github.com/metaneutrons/ugos-cli/commit/5a827097b7af4f0158d4efbe210df34066a44dea))
* **release:** publish before the package channels run ([#39](https://github.com/metaneutrons/ugos-cli/issues/39)) ([e71a42f](https://github.com/metaneutrons/ugos-cli/commit/e71a42f18a4be09812c4883d6f2712d5c75e16a5))

## [0.11.0](https://github.com/metaneutrons/ugos-cli/compare/v0.10.1...v0.11.0) (2026-09-03)


### Features

* **release:** add signed APT and AUR channels, harden the workflow ([213a350](https://github.com/metaneutrons/ugos-cli/commit/213a3500943cb894db6e6fd10d434c03389f9698))


### Bug Fixes

* **ci:** drop an unsupported cooldown key from the actions entry ([#21](https://github.com/metaneutrons/ugos-cli/issues/21)) ([69496a5](https://github.com/metaneutrons/ugos-cli/commit/69496a50deefd11e21576746c9dec7f2e27073fa))
* **ci:** tolerate the clippy lint added in 1.98 ([8623191](https://github.com/metaneutrons/ugos-cli/commit/8623191e65f1d6f1117829253436b50024263c37))
* **deps:** drop the tabled derive to shed proc-macro-error2 ([96ef3c7](https://github.com/metaneutrons/ugos-cli/commit/96ef3c76b35091c5a48994726d65751aa98065f9))
* **deps:** move the hash crates to the RustCrypto 0.11 line ([#35](https://github.com/metaneutrons/ugos-cli/issues/35)) ([3853426](https://github.com/metaneutrons/ugos-cli/commit/3853426904dfbbe2616015f85fbc821e7fcaa812))
* **release:** bump internal dependencies and sync the lockfile ([#32](https://github.com/metaneutrons/ugos-cli/issues/32)) ([4d09949](https://github.com/metaneutrons/ugos-cli/commit/4d09949b4dc234b6d51b8584fc4b16cd7f4bb0a4))
* **release:** publish the draft once every channel has succeeded ([#34](https://github.com/metaneutrons/ugos-cli/issues/34)) ([c559e65](https://github.com/metaneutrons/ugos-cli/commit/c559e653199b709eede14c8d301bac9acf376434))

## [0.10.1](https://github.com/metaneutrons/ugos-cli/compare/v0.10.0...v0.10.1) (2026-08-19)


### Bug Fixes

* **security:** address the actionable Codacy findings ([4ef9a21](https://github.com/metaneutrons/ugos-cli/commit/4ef9a21af193ce7036605954d4cd4fceabcb21be))

## [0.10.0](https://github.com/metaneutrons/ugos-cli/compare/v0.9.0...v0.10.0) (2026-08-18)


### Features

* **snapshot:** manage filesystem snapshots of shares and homes ([b0d7f3e](https://github.com/metaneutrons/ugos-cli/commit/b0d7f3e4c52c893c22d95e2fca5c1b8c506a6587))

## [0.9.0](https://github.com/metaneutrons/ugos-cli/compare/v0.8.0...v0.9.0) (2026-08-18)


### ⚠ BREAKING CHANGES

* **tls:** UgosClient::connect and from_session take a TlsPolicy. Connections to a host whose certificate was never recorded now pin it on first use instead of accepting anything.

### Features

* **tls:** pin the NAS certificate on first use ([246de01](https://github.com/metaneutrons/ugos-cli/commit/246de018ed35ab9d347465f4929dab85ec5634cd))


### Bug Fixes

* **error:** keep the session token out of error messages ([e349b62](https://github.com/metaneutrons/ugos-cli/commit/e349b62c786b24103d0449ff670b76f00fce3cb6))

## [0.8.0](https://github.com/metaneutrons/ugos-cli/compare/v0.7.0...v0.8.0) (2026-08-18)


### ⚠ BREAKING CHANGES

* **deps:** the minimum supported Rust version is now 1.88.

### Bug Fixes

* **deps:** raise MSRV to 1.88 so time can be updated ([1e069d6](https://github.com/metaneutrons/ugos-cli/commit/1e069d60297a2fe9a3bcc775f907277dfb3fae53))

## [0.7.0](https://github.com/metaneutrons/ugos-cli/compare/v0.6.0...v0.7.0) (2026-08-18)


### ⚠ BREAKING CHANGES

* **log:** `ugos log` is now the system log. The KVM audit log it used to show is `ugos vm log`.

### Features

* **client:** encrypted requests now work ([dab3d9b](https://github.com/metaneutrons/ugos-cli/commit/dab3d9b422cda6a0c27804cc0621aceb19b5360e))
* **client:** implement UGOS request encryption (not yet accepted) ([a1c6568](https://github.com/metaneutrons/ugos-cli/commit/a1c6568c33a5aa62cd03a9f7571b0d1fb21becdc))
* **download:** queue downloads for the NAS to fetch ([1d70cd4](https://github.com/metaneutrons/ugos-cli/commit/1d70cd47af58b2c8430a69f6971597f508c85fd9))
* **fs:** browse and manage files on the NAS ([e4be161](https://github.com/metaneutrons/ugos-cli/commit/e4be16193eb104b3120a21206cd72eab7461b5ba))
* **fs:** upload and download files ([86151c8](https://github.com/metaneutrons/ugos-cli/commit/86151c8824653ae8b56af55b497b9bd71498082d))
* **log:** add the system log and user accounts ([2274f77](https://github.com/metaneutrons/ugos-cli/commit/2274f7765cc58068833c02c2bbae0bd9fdfe43e0))
* **system:** add machine info and live monitoring ([2d16e8e](https://github.com/metaneutrons/ugos-cli/commit/2d16e8ef15dffbf53c7904f3e5136daf3560d5fd))

## [0.6.0](https://github.com/metaneutrons/ugos-cli/compare/v0.5.0...v0.6.0) (2026-08-18)


### Features

* **storage:** report how many VMs each volume holds ([7da654e](https://github.com/metaneutrons/ugos-cli/commit/7da654e0da72522fdd98b309e676a9db89ef16c1))

## [0.5.0](https://github.com/metaneutrons/ugos-cli/compare/v0.4.0...v0.5.0) (2026-08-18)


### Features

* **image:** ISO upload from file or URL, plus a delete fix ([e409d26](https://github.com/metaneutrons/ugos-cli/commit/e409d26add87dbadf5dd9fe8aa75c83b08281d73))
* **image:** upload ISOs from a local file or a URL ([20e29de](https://github.com/metaneutrons/ugos-cli/commit/20e29de83dfb8d4b6cb1cba5811a9bebe675d16a))
* **kvm:** add overview, per-VM storage usage and PCI passthrough listing ([4022816](https://github.com/metaneutrons/ugos-cli/commit/402281658aa7ad499c71580bccddb2f3f9f044c8))
* **kvm:** explain failures using the web UI's validators ([12d0e7e](https://github.com/metaneutrons/ugos-cli/commit/12d0e7e0e8e1a3e860796effb69024fd50938923))


### Bug Fixes

* **auth:** report why a login was rejected ([0d90eed](https://github.com/metaneutrons/ugos-cli/commit/0d90eed29e3e689ba8f6c0490de2decd6fc36875)), closes [#3](https://github.com/metaneutrons/ugos-cli/issues/3)
* **image:** send the right parameter name when deleting an image ([647b2bd](https://github.com/metaneutrons/ugos-cli/commit/647b2bdc2555b54942f9f9949e1f0d0fe3541482))
* **snapshot:** use the parameters UGOS actually expects ([9e17b41](https://github.com/metaneutrons/ugos-cli/commit/9e17b414af9a6095cda5ccbb4e6cb60b63236fd2))

## [0.4.0](https://github.com/metaneutrons/ugos-cli/compare/v0.3.4...v0.4.0) (2026-08-17)


### Features

* **vm:** flexible create/update, plus KVM fixes verified on a live NAS ([9bffe0f](https://github.com/metaneutrons/ugos-cli/commit/9bffe0fef8fcf65a1e27fbda1c1e0e15a7262363))
* **vm:** give create and update the full device surface ([9cd74bd](https://github.com/metaneutrons/ugos-cli/commit/9cd74bd62307c09a8d48fff94f5e6718e9d9701b))


### Bug Fixes

* **client:** report API error codes instead of decode failures ([fca1b27](https://github.com/metaneutrons/ugos-cli/commit/fca1b27872728c57134ffab98b3cdb5a0207d030))
* **kvm:** correct the create and update request bodies ([0c66d44](https://github.com/metaneutrons/ugos-cli/commit/0c66d44cba7d94672ed9685bed822515e02b3525))
* **release:** publish directly from release please ([c9c39e1](https://github.com/metaneutrons/ugos-cli/commit/c9c39e13a812173e7962292580002d7990fc5191))

## [0.3.4](https://github.com/metaneutrons/ugos-cli/compare/v0.3.3...v0.3.4) (2026-08-09)


### Bug Fixes

* **docker:** accept null container list fields ([ecc0bd0](https://github.com/metaneutrons/ugos-cli/commit/ecc0bd09d123df929debab6bb0aa570cc6d000a7))

## [0.3.3](https://github.com/metaneutrons/ugos-cli/compare/v0.3.2...v0.3.3) (2026-08-07)


### Bug Fixes

* ComposeProject.containerList can be null right after creation ([da6b772](https://github.com/metaneutrons/ugos-cli/commit/da6b772bd39f41aceca8cc6e927ab8ab9b7d9b42))

## [0.3.2](https://github.com/metaneutrons/ugos-cli/compare/v0.3.1...v0.3.2) (2026-08-07)


### Bug Fixes

* don't report false failure when CreateContainer needs to pull first ([1f5eb6e](https://github.com/metaneutrons/ugos-cli/commit/1f5eb6e1bdfc739490464fcdd3b8184d7eae5d7a))
* GetDockerSharedFolder response is {result: string}, not a bare string ([3f99ddf](https://github.com/metaneutrons/ugos-cli/commit/3f99ddf546cdfbf6f6f72db4cddddedd822eb009))

## [0.3.1](https://github.com/metaneutrons/ugos-cli/compare/v0.3.0...v0.3.1) (2026-08-07)


### Bug Fixes

* send full image:tag string in CreateContainer, not just repo name ([a68fb4a](https://github.com/metaneutrons/ugos-cli/commit/a68fb4a996b569f84e3fc8558ee82e3be8f1b63e))

## [0.3.0](https://github.com/metaneutrons/ugos-cli/compare/v0.2.0...v0.3.0) (2026-08-07)


### Features

* add Docker Compose project management (create/list/show/start/stop/restart/remove) ([126b5a0](https://github.com/metaneutrons/ugos-cli/commit/126b5a03ed5cc71dab957a2abfd7e597f9ecaa72))
* add Docker container and image management ([9cfc4f4](https://github.com/metaneutrons/ugos-cli/commit/9cfc4f4542dbbb53400fc538ab0b9e9659a0f54b))
* add Docker container create, show ([8627b7f](https://github.com/metaneutrons/ugos-cli/commit/8627b7f28fa353ae271864ae860e5c34108a3988))
* add VM create/update and OVA export/import ([7d24c51](https://github.com/metaneutrons/ugos-cli/commit/7d24c51b580441470a36116a224c43a88f0e7faa))
* complete KVM and Docker to 100% coverage ([c6e13e3](https://github.com/metaneutrons/ugos-cli/commit/c6e13e3ecd2dfc07e056f5331f17636ef6f29dcf))
* complete KVM API coverage ([ffe4d7a](https://github.com/metaneutrons/ugos-cli/commit/ffe4d7afd53e57843a21690cded21b5bdb1f11d6))
* early validation for create flags ([2e096b7](https://github.com/metaneutrons/ugos-cli/commit/2e096b7d49f04c957aa0de5b5c4015679a0b2697))
* replace JSON file create/update with proper CLI flags ([8497174](https://github.com/metaneutrons/ugos-cli/commit/849717440f5e715cefbc60bd34cfe0f9059279e2))


### Bug Fixes

* correct CreateContainer port mapping fields and add missing gpuIds/subnetSettings ([e7e8026](https://github.com/metaneutrons/ugos-cli/commit/e7e8026ce557cd47e83919d32a1f0b0617cb6140))
* correct Docker container/image types from real API responses ([85b150a](https://github.com/metaneutrons/ugos-cli/commit/85b150a7706c92acf0b4fa82dd866338532e51a2))
* correct Docker image type fields and image download body ([250f42a](https://github.com/metaneutrons/ugos-cli/commit/250f42a003c4804a2510df6fdf17ef0b85f4f6c0))
* enterprise-grade hardening ([6a418dc](https://github.com/metaneutrons/ugos-cli/commit/6a418dc0dcec8395b68ac6a77e293db6d2b7b645))
* hide password value in CLI help output ([19d0e6f](https://github.com/metaneutrons/ugos-cli/commit/19d0e6fc376222d23439d90f4454caad8007414f))
* MCP tool schemas — use plain string type instead of nullable ([65b5a86](https://github.com/metaneutrons/ugos-cli/commit/65b5a86a526c5d6d9c899f6b54e6110907ba720d))
* split too-long doc comment paragraph on SubnetSetting ([0d32767](https://github.com/metaneutrons/ugos-cli/commit/0d3276790e27a9ebe18e015f1060af350be21230))
* unbreak CI clippy --all-targets (unwrap/panic/module_inception in tests) ([52c5c09](https://github.com/metaneutrons/ugos-cli/commit/52c5c096b23c8f91c4072b012ae7160681d86bc1))
* wire tool_handler to ServerHandler — MCP tools now actually work ([d241044](https://github.com/metaneutrons/ugos-cli/commit/d241044600938ccb4f153695523eafa1dcbb27ad))

## [0.2.0](https://github.com/metaneutrons/ugos-cli/compare/v0.1.0...v0.2.0) (2026-04-12)


### Features

* add Homebrew tap publishing to release workflow ([8df6239](https://github.com/metaneutrons/ugos-cli/commit/8df623953f78c710bcd2d730f75060e6a96a040f))
* initial implementation ([1fcdcc3](https://github.com/metaneutrons/ugos-cli/commit/1fcdcc36b5e0f38f398baa61c7098537222a4778))


### Bug Fixes

* clean up Homebrew formula generation in release workflow ([80af366](https://github.com/metaneutrons/ugos-cli/commit/80af3663d4c90db91f8f243de198e6f72d85fa36))
