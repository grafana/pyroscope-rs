# Changelog

## [3.0.0](https://github.com/grafana/pyroscope-rs/compare/lib-2.2.0...lib-3.0.0) (2026-12-31)


### ⚠ BREAKING CHANGES

* **pprof:** replace smallvec with a fixed frame array and set MSRV to 1.95 ([#649](https://github.com/grafana/pyroscope-rs/issues/649))

### Bug Fixes

* **agent:** join the report worker and clean up after errors or panics ([#651](https://github.com/grafana/pyroscope-rs/issues/651)) ([76a8386](https://github.com/grafana/pyroscope-rs/commit/76a8386aa7ec382272e7eed1ba45b0c17e6ad24e))
* **ci:** refresh e2e fixture lockfiles for pyroscope 2.2.0 ([#641](https://github.com/grafana/pyroscope-rs/issues/641)) ([872c759](https://github.com/grafana/pyroscope-rs/commit/872c759df524f401b6a73a79fb3babd4703c4a69))
* **deps:** require url 2.5.9 for downstream builds ([#662](https://github.com/grafana/pyroscope-rs/issues/662)) ([dbeb6be](https://github.com/grafana/pyroscope-rs/commit/dbeb6be966f15d70424ece97db6a5ff280a4fb1b))
* **deps:** update jemalloc_pprof to 0.10 ([#664](https://github.com/grafana/pyroscope-rs/issues/664)) ([5ea72ec](https://github.com/grafana/pyroscope-rs/commit/5ea72ec236bc1aa6c7efcb65637761b35843405d))
* **deps:** update rust crate framehop to 0.17 ([#638](https://github.com/grafana/pyroscope-rs/issues/638)) ([62386ea](https://github.com/grafana/pyroscope-rs/commit/62386ea83c0b00cae8d8d3c8c000bbec5ad057e6))
* **pprof:** sum sample counts for stacks differing only in timestamp ([#670](https://github.com/grafana/pyroscope-rs/issues/670)) ([92a9ee6](https://github.com/grafana/pyroscope-rs/commit/92a9ee66bd0225a18efa146eadcfd01a8f0a115e))
* **session:** report upload failures with bounded response diagnostics ([#659](https://github.com/grafana/pyroscope-rs/issues/659)) ([4d4f897](https://github.com/grafana/pyroscope-rs/commit/4d4f8976592cc2194a0254b39096cd04bbb76bc5))
* **session:** restrict profile upload redirects to the configured origin ([#658](https://github.com/grafana/pyroscope-rs/issues/658)) ([26019df](https://github.com/grafana/pyroscope-rs/commit/26019df4c5650198c64c6e4f2951d6adc7f878a6))
* **timer:** own timerfd, epoll and kqueue descriptors ([#657](https://github.com/grafana/pyroscope-rs/issues/657)) ([feb5e8e](https://github.com/grafana/pyroscope-rs/commit/feb5e8e591ee3992403da0b199a89a704e201653))


### Performance Improvements

* **mimalloc:** skip diagnostic snapshots when warnings are compiled out ([#652](https://github.com/grafana/pyroscope-rs/issues/652)) ([57a6ffb](https://github.com/grafana/pyroscope-rs/commit/57a6ffbd4fdecf62294e87fa11aed95e1bd1253b))
* **session:** reduce profile upload allocations and validate upload URLs ([#650](https://github.com/grafana/pyroscope-rs/issues/650)) ([25d2b75](https://github.com/grafana/pyroscope-rs/commit/25d2b754351f2f7b22b4077d1e21319e5cca04d7))


### Miscellaneous Chores

* **deps:** refresh serde_json and tokio in fixture lockfiles ([#663](https://github.com/grafana/pyroscope-rs/issues/663)) ([c33c7ab](https://github.com/grafana/pyroscope-rs/commit/c33c7abfb5c2c178a2095ed1cca6eed60bd5b13e))
* **deps:** upgrade the RustFS fixture allocator to 0.8.2 ([#661](https://github.com/grafana/pyroscope-rs/issues/661)) ([47d7a69](https://github.com/grafana/pyroscope-rs/commit/47d7a6944c4a8acf09e60254350d54158ea97b09))
* **deps:** upgrade upstream mimalloc to 3.7.3 ([#660](https://github.com/grafana/pyroscope-rs/issues/660)) ([8147f13](https://github.com/grafana/pyroscope-rs/commit/8147f1313fcddbe710d7bbe129c8864dd29f20f1))


### Code Refactoring

* **pprof:** replace smallvec with a fixed frame array and set MSRV to 1.95 ([#649](https://github.com/grafana/pyroscope-rs/issues/649)) ([a827cb9](https://github.com/grafana/pyroscope-rs/commit/a827cb9eb260a314d38221d2cfe0020a3ebca1c1))
* **profiling:** migrate to standalone mimalloc-profiling ([#648](https://github.com/grafana/pyroscope-rs/issues/648)) ([50ed853](https://github.com/grafana/pyroscope-rs/commit/50ed8539ed183b50a519ac46896f53b6be78272f))


### Continuous Integration

* run cargo audit on PRs and daily ([#587](https://github.com/grafana/pyroscope-rs/issues/587)) ([c49172f](https://github.com/grafana/pyroscope-rs/commit/c49172f63636690552e29d926d5a100abd52be4d))

## [2.2.0](https://github.com/grafana/pyroscope-rs/compare/lib-2.1.5...lib-2.2.0) (2026-12-14)


### Features

* **mimalloc:** add experimental memory profiling with loss diagnostics ([#631](https://github.com/grafana/pyroscope-rs/issues/631)) ([79348dc](https://github.com/grafana/pyroscope-rs/commit/79348dc0d398b120d5e5e97745f3a09409ce78bc))


### Bug Fixes

* **security/unknown/e2e:** update module golang.org/x/net to v0.64.0 [security] ([#640](https://github.com/grafana/pyroscope-rs/issues/640)) ([e561113](https://github.com/grafana/pyroscope-rs/commit/e5611131127788ae2e3f3900fee0a35d90eb03b1))
* **security/unknown/:** update rust crate serde_json to v1.0.157 [security] ([#639](https://github.com/grafana/pyroscope-rs/issues/639)) ([e53bfc2](https://github.com/grafana/pyroscope-rs/commit/e53bfc29e5d9dc2db4084987d9e749a8bf4dabe7))
* **security/unknown/:** update rust crate url to v2.5.9 [security] ([#634](https://github.com/grafana/pyroscope-rs/issues/634)) ([67df122](https://github.com/grafana/pyroscope-rs/commit/67df1229ee8de1c331db901bd2026bbe3f9f7d97))


### Miscellaneous Chores

* **deps:** lock file maintenance ([#621](https://github.com/grafana/pyroscope-rs/issues/621)) ([adb1a04](https://github.com/grafana/pyroscope-rs/commit/adb1a0458bbf45465bff5618a440af4de889cc70))
* **deps:** lock file maintenance ([#628](https://github.com/grafana/pyroscope-rs/issues/628)) ([1062aaf](https://github.com/grafana/pyroscope-rs/commit/1062aafed524517c7efb1394a5865204637c1d2e))
* **deps:** update backtrace to 0.3.77 ([#623](https://github.com/grafana/pyroscope-rs/issues/623)) ([563abdf](https://github.com/grafana/pyroscope-rs/commit/563abdf508ff2cce10511e4212576ed2ed022886))
* **deps:** update rust crate log to v0.4.35 ([#625](https://github.com/grafana/pyroscope-rs/issues/625)) ([73cd875](https://github.com/grafana/pyroscope-rs/commit/73cd875f82141aa9068a86439e1757402b58a586))
* **deps:** update rust crate memmap2 to v0.9.12 ([#619](https://github.com/grafana/pyroscope-rs/issues/619)) ([f7a10aa](https://github.com/grafana/pyroscope-rs/commit/f7a10aac1d4d8b1941265b5c314e6fe68a2011cc))
* **deps:** update rust-lang/crates-io-auth-action action to v1.0.6 ([#620](https://github.com/grafana/pyroscope-rs/issues/620)) ([9119e47](https://github.com/grafana/pyroscope-rs/commit/9119e47261bff34d3c312d392867bab897b5b1eb))
* **deps:** update rustfs-mimalloc-profiling to 0.7.6 and object to 0.41.0 ([#636](https://github.com/grafana/pyroscope-rs/issues/636)) ([6efb66e](https://github.com/grafana/pyroscope-rs/commit/6efb66efb8349903ea18fa0f528ae9ae0deab34c))
* **renovate:** track rust images in CI test matrix ([#612](https://github.com/grafana/pyroscope-rs/issues/612)) ([cca1bd2](https://github.com/grafana/pyroscope-rs/commit/cca1bd294b24ccc5cf98450d88f7377d177e3fbd))

## [2.1.5](https://github.com/grafana/pyroscope-rs/compare/lib-2.1.4...lib-2.1.5) (2026-10-22)


### Bug Fixes

* **deps:** bump quinn-proto and chacha20 for security advisories ([#617](https://github.com/grafana/pyroscope-rs/issues/617)) ([79a6f23](https://github.com/grafana/pyroscope-rs/commit/79a6f236e8c223be52ea6a5b6b8eda7a0b774523))


### Miscellaneous Chores

* add sdks-profiling-rust to CODEOWNERS ([#614](https://github.com/grafana/pyroscope-rs/issues/614)) ([342b78a](https://github.com/grafana/pyroscope-rs/commit/342b78acc6e72a4c6a2ac22a98ef304a9ce2ad48))

## [2.1.4](https://github.com/grafana/pyroscope-rs/compare/lib-2.1.3...lib-2.1.4) (2026-10-22)


### Miscellaneous Chores

* **deps:** bump rustls from 0.23.43 to 0.23.46 ([#615](https://github.com/grafana/pyroscope-rs/issues/615)) ([2465b1c](https://github.com/grafana/pyroscope-rs/commit/2465b1c62ef62317628493927c0840af94551ee0))

## [2.1.3](https://github.com/grafana/pyroscope-rs/compare/lib-2.1.2...lib-2.1.3) (2026-10-21)


### Bug Fixes

* **deps:** update rustls-webpki and webpki-root-certs (CVE-2026-111943) ([#613](https://github.com/grafana/pyroscope-rs/issues/613)) ([4727c86](https://github.com/grafana/pyroscope-rs/commit/4727c86a06cb4b7c196664457676f8319a1d1fa4))


### Performance Improvements

* **session:** reduce profile upload CPU and allocation overhead ([#603](https://github.com/grafana/pyroscope-rs/issues/603)) ([e8fe051](https://github.com/grafana/pyroscope-rs/commit/e8fe0513bcdbb09b28445b1e70e857e07146bf7b))


### Miscellaneous Chores

* **deps:** lock file maintenance ([#577](https://github.com/grafana/pyroscope-rs/issues/577)) ([9c25166](https://github.com/grafana/pyroscope-rs/commit/9c25166f9195a7076024bdbaf7b410a1c79788f7))
* **deps:** pin dependencies ([#591](https://github.com/grafana/pyroscope-rs/issues/591)) ([0728485](https://github.com/grafana/pyroscope-rs/commit/0728485c295707eeea16abdb83449b04de39b120))
* **deps:** update actions/checkout action to v6.1.0 ([#600](https://github.com/grafana/pyroscope-rs/issues/600)) ([381a98e](https://github.com/grafana/pyroscope-rs/commit/381a98e5648058c2a438a0dcbb1fbcb1d906f870))
* **deps:** update actions/checkout action to v7 ([#611](https://github.com/grafana/pyroscope-rs/issues/611)) ([376e476](https://github.com/grafana/pyroscope-rs/commit/376e476ad0ce20d66bddeba5f5f07f0b58d65a57))
* **deps:** update rust crate env_logger to v0.11.11 ([#592](https://github.com/grafana/pyroscope-rs/issues/592)) ([b5b7c21](https://github.com/grafana/pyroscope-rs/commit/b5b7c2113ced198ee4bd2acd6057a35daacc115e))
* **deps:** update rust crate flate2 to v1.1.10 ([#604](https://github.com/grafana/pyroscope-rs/issues/604)) ([a243603](https://github.com/grafana/pyroscope-rs/commit/a243603013652a98947a6257210931c33e8f7f8f))
* **deps:** update rust crate libc to v0.2.190 ([#593](https://github.com/grafana/pyroscope-rs/issues/593)) ([2346910](https://github.com/grafana/pyroscope-rs/commit/234691066c334d9a30aaaeb6253a8777284f637f))
* **deps:** update rust crate libc to v0.2.191 ([#606](https://github.com/grafana/pyroscope-rs/issues/606)) ([5ce6c78](https://github.com/grafana/pyroscope-rs/commit/5ce6c789d6497107b170619d6c2460ea74f8212c))
* **deps:** update rust crate libflate to v2.3.2 ([#607](https://github.com/grafana/pyroscope-rs/issues/607)) ([5707520](https://github.com/grafana/pyroscope-rs/commit/57075203a80272adcd7fa7f6f818dbd2b4454677))
* **deps:** update rust crate log to v0.4.34 ([#595](https://github.com/grafana/pyroscope-rs/issues/595)) ([1aaa7c6](https://github.com/grafana/pyroscope-rs/commit/1aaa7c66101a69642695fba5de1227d9ff418e04))
* **deps:** update rust crate reqwest to v0.13.5 ([#596](https://github.com/grafana/pyroscope-rs/issues/596)) ([b9662a2](https://github.com/grafana/pyroscope-rs/commit/b9662a2da787eaf49e7cc34e0d7ff2bd6cac885d))
* **deps:** update rust crate serde_json to v1.0.154 ([#597](https://github.com/grafana/pyroscope-rs/issues/597)) ([25dc16e](https://github.com/grafana/pyroscope-rs/commit/25dc16e79597392ceaf1f77b35e7688cff37d968))
* **deps:** update rust crate smallvec to v1.16.3 ([#609](https://github.com/grafana/pyroscope-rs/issues/609)) ([46c2f38](https://github.com/grafana/pyroscope-rs/commit/46c2f38adac6f43ab25f6680f448c2ab26c14753))
* **deps:** update rust crate spin to v0.12.3 ([#598](https://github.com/grafana/pyroscope-rs/issues/598)) ([82ffa57](https://github.com/grafana/pyroscope-rs/commit/82ffa5743df2b1fdc73451e2eae33f77ffff487a))
* **deps:** update rust crate thiserror to v2.0.21 ([#599](https://github.com/grafana/pyroscope-rs/issues/599)) ([6c34574](https://github.com/grafana/pyroscope-rs/commit/6c345749c5debbb9f95cda6325d74b7f5bbe7b93))
* **deps:** update rust crate uuid to v1.28.0 ([#610](https://github.com/grafana/pyroscope-rs/issues/610)) ([b56da70](https://github.com/grafana/pyroscope-rs/commit/b56da70684fa204f5e6666afe89189b9d3c104ad))
* **deps:** update rust-lang/crates-io-auth-action action to v1.0.5 ([#605](https://github.com/grafana/pyroscope-rs/issues/605)) ([433125c](https://github.com/grafana/pyroscope-rs/commit/433125c22ae20b44f0fe6c5b52c6e029509cae9a))

## [2.1.2](https://github.com/grafana/pyroscope-rs/compare/lib-2.1.1...lib-2.1.2) (2026-10-14)


### Bug Fixes

* **deps:** address ruzstd decompression advisory ([#586](https://github.com/grafana/pyroscope-rs/issues/586)) ([0c8fa18](https://github.com/grafana/pyroscope-rs/commit/0c8fa182ac848c779bc8a9be5de210eedf84ee69))


### Miscellaneous Chores

* **deps:** lock file maintenance ([#575](https://github.com/grafana/pyroscope-rs/issues/575)) ([36997b8](https://github.com/grafana/pyroscope-rs/commit/36997b80fc981ff97d46b405c5be4cc99056d2c6))


### Continuous Integration

* check documentation build with cargo doc ([#582](https://github.com/grafana/pyroscope-rs/issues/582)) ([e199a22](https://github.com/grafana/pyroscope-rs/commit/e199a22cc85105a57dadc6a1429e593f36627b06))

## [2.1.1](https://github.com/grafana/pyroscope-rs/compare/lib-2.1.0...lib-2.1.1) (2026-07-21)


### Bug Fixes

* avoid slice construction in address validation ([#569](https://github.com/grafana/pyroscope-rs/issues/569)) ([d6f45fe](https://github.com/grafana/pyroscope-rs/commit/d6f45fef1443d26c64a40721013ecfa7b1d3eccd))


### Miscellaneous Chores

* **deps:** lock file maintenance ([#570](https://github.com/grafana/pyroscope-rs/issues/570)) ([c37f52e](https://github.com/grafana/pyroscope-rs/commit/c37f52e71719da9ddb4a32ac8386a4c94534c805))

## [2.1.0](https://github.com/grafana/pyroscope-rs/compare/lib-2.0.6...lib-2.1.0) (2026-07-07)


### Features

* add a method to set the timer's ticker in PyroscopeAgent ([#557](https://github.com/grafana/pyroscope-rs/issues/557)) ([cc13d38](https://github.com/grafana/pyroscope-rs/commit/cc13d38cb5e84017a4f5e229648457b790bd6a1a))
* add otel.scope.name, otel.scope.version, process.runtime.name, process.runtime.version labels ([#562](https://github.com/grafana/pyroscope-rs/issues/562)) ([32f076e](https://github.com/grafana/pyroscope-rs/commit/32f076efd45aa2f3f203eb0bf8b03f222cb40648))


### Bug Fixes

* **security/unknown/:** update security memmap2 to v0.9.11 [security] ([#558](https://github.com/grafana/pyroscope-rs/issues/558)) ([d4d83f8](https://github.com/grafana/pyroscope-rs/commit/d4d83f8d350d927739c79a53bcfd7cd0115c77a4))


### Miscellaneous Chores

* bump nix ([#566](https://github.com/grafana/pyroscope-rs/issues/566)) ([1c02f30](https://github.com/grafana/pyroscope-rs/commit/1c02f3058135d1db06262ca57ead33fdc1593e6f))
* **deps:** lock file maintenance ([#555](https://github.com/grafana/pyroscope-rs/issues/555)) ([3917b99](https://github.com/grafana/pyroscope-rs/commit/3917b99d6de4f4d6cec078aba2ec7b6f4e7044c7))

## [2.0.6](https://github.com/grafana/pyroscope-rs/compare/lib-2.0.5...lib-2.0.6) (2026-05-28)


### Miscellaneous Chores

* **deps:** vendor pprofrs ([#552](https://github.com/grafana/pyroscope-rs/issues/552)) ([6684026](https://github.com/grafana/pyroscope-rs/commit/6684026ba0ea4fc997e4869703d671f23ee377a7))


### Continuous Integration

* remove pr-title-check workflow ([#549](https://github.com/grafana/pyroscope-rs/issues/549)) ([e4739e4](https://github.com/grafana/pyroscope-rs/commit/e4739e4bfa280e771fbd932f39d53faa599718ba))

## [2.0.5](https://github.com/grafana/pyroscope-rs/compare/lib-2.0.4...lib-2.0.5) (2026-05-27)


### Miscellaneous Chores

* **deps:** Remove unnecessary framehop dep ([#550](https://github.com/grafana/pyroscope-rs/issues/550)) ([d9c0e02](https://github.com/grafana/pyroscope-rs/commit/d9c0e02c7386b3a55e0270083c1135cac0e3ce0e))

## [2.0.4](https://github.com/grafana/pyroscope-rs/compare/lib-2.0.3...lib-2.0.4) (2026-05-20)


### Bug Fixes

* do not recreate profiling guard, just reset the data ([#518](https://github.com/grafana/pyroscope-rs/issues/518)) ([b1fe114](https://github.com/grafana/pyroscope-rs/commit/b1fe1141ee0d86caa59db383298c818763f3fa95))
* remove kindasafe CI leftovers ([#521](https://github.com/grafana/pyroscope-rs/issues/521)) ([f8bc0f3](https://github.com/grafana/pyroscope-rs/commit/f8bc0f31c3b775b9d0e97fb412af76059f0819ec))


### Miscellaneous Chores

* **deps:** bump openssl from 0.10.79 to 0.10.80 ([#548](https://github.com/grafana/pyroscope-rs/issues/548)) ([f3ed911](https://github.com/grafana/pyroscope-rs/commit/f3ed911e8b179d6fd63eacc2a793e884f126dfa0))
* **deps:** lock file maintenance ([#535](https://github.com/grafana/pyroscope-rs/issues/535)) ([9554564](https://github.com/grafana/pyroscope-rs/commit/955456438ea768adfe0a89cd1ef7da22e7974bcd))
* **deps:** lock file maintenance ([#541](https://github.com/grafana/pyroscope-rs/issues/541)) ([3abc7b6](https://github.com/grafana/pyroscope-rs/commit/3abc7b6d0c01f420a16cd2d08f44f10424c3ef3c))
* **deps:** lock file maintenance ([#547](https://github.com/grafana/pyroscope-rs/issues/547)) ([cd30ebf](https://github.com/grafana/pyroscope-rs/commit/cd30ebfb07bfbf243125df53f051a2f2d1dd5d63))
* **deps:** pin rust docker tag to a9cfb75 ([#544](https://github.com/grafana/pyroscope-rs/issues/544)) ([ea14091](https://github.com/grafana/pyroscope-rs/commit/ea140911e4b8bbabc8c42fbb2c7d43e0384ec4fe))
* **deps:** remove names crate dependency ([#527](https://github.com/grafana/pyroscope-rs/issues/527)) ([5893aac](https://github.com/grafana/pyroscope-rs/commit/5893aacb5bc3660dcd269b2fee33847f1fe1ab82))
* **deps:** update rust crate libc to v0.2.186 ([#533](https://github.com/grafana/pyroscope-rs/issues/533)) ([a7468c1](https://github.com/grafana/pyroscope-rs/commit/a7468c1db5d7955dfa0eb702a8b0371775ff2350))
* **deps:** update rust crate reqwest to v0.13.3 ([#539](https://github.com/grafana/pyroscope-rs/issues/539)) ([b8c6fbb](https://github.com/grafana/pyroscope-rs/commit/b8c6fbb97cc5f3b22185be35c9e19e72237b912e))
* **deps:** update rust:trixie docker digest to a9cfb75 ([#538](https://github.com/grafana/pyroscope-rs/issues/538)) ([bff1d5d](https://github.com/grafana/pyroscope-rs/commit/bff1d5d98f2a81d7a291c257bfb8291b41ffc8e5))
* **renovate:** vulnerabilities-only with profiling deps allowlist ([#540](https://github.com/grafana/pyroscope-rs/issues/540)) ([4aa8e56](https://github.com/grafana/pyroscope-rs/commit/4aa8e5656472a08ddea21cb2128b85203920243b))


### Continuous Integration

* add ARM cross-compilation test job ([#536](https://github.com/grafana/pyroscope-rs/issues/536)) ([54bb03f](https://github.com/grafana/pyroscope-rs/commit/54bb03f6996a74ad98cc75bdd08d790bce61efa3))
* auto-publish to crates.io after release-please PR merge ([#529](https://github.com/grafana/pyroscope-rs/issues/529)) ([a4f76b6](https://github.com/grafana/pyroscope-rs/commit/a4f76b6f9de6b6c35e4d947aba4dbfe49d8c019a))
* Potential fix for code scanning alert no. 14: Workflow does not contain permissions ([#542](https://github.com/grafana/pyroscope-rs/issues/542)) ([51ac4b7](https://github.com/grafana/pyroscope-rs/commit/51ac4b78e4a8cc0c8130984b52181fce12e3589f))

## [2.0.3](https://github.com/grafana/pyroscope-rs/compare/lib-2.0.2...lib-2.0.3) (2026-04-26)


### Bug Fixes

* **epoll:** use libc::c_long for itimerspec fields ([#532](https://github.com/grafana/pyroscope-rs/issues/532)) ([093406e](https://github.com/grafana/pyroscope-rs/commit/093406e667175e5bc28ca7a1c5efe62be6b9b4a0))


### Miscellaneous Chores

* **deps:** update googleapis/release-please-action action to v5 ([#530](https://github.com/grafana/pyroscope-rs/issues/530)) ([6c97b9d](https://github.com/grafana/pyroscope-rs/commit/6c97b9d414c7a1e26b07334a1cf0922e1c2cd2c9))

## [2.0.2](https://github.com/grafana/pyroscope-rs/compare/lib-2.0.1...lib-2.0.2) (2026-04-24)


### Miscellaneous Chores

* **deps:** bump rustls-webpki from 0.103.12 to 0.103.13 ([#524](https://github.com/grafana/pyroscope-rs/issues/524)) ([935384d](https://github.com/grafana/pyroscope-rs/commit/935384dc4d3479a1a12df2502898a8813b775884))
* **deps:** lock file maintenance ([#522](https://github.com/grafana/pyroscope-rs/issues/522)) ([4bd95bb](https://github.com/grafana/pyroscope-rs/commit/4bd95bb47f84f3aa6db6aa22173a7d74f774ab45))
* **deps:** update dependency ruby to v4.0.3 ([#523](https://github.com/grafana/pyroscope-rs/issues/523)) ([e126aa2](https://github.com/grafana/pyroscope-rs/commit/e126aa24517ba6efea62302e465ea736e4cef54c))
* **deps:** update rust:trixie docker digest to e4f09e8 ([#515](https://github.com/grafana/pyroscope-rs/issues/515)) ([f450327](https://github.com/grafana/pyroscope-rs/commit/f450327b1901f43d97d96eee5e0d73ccb64aa768))

## [2.0.1](https://github.com/grafana/pyroscope-rs/compare/lib-2.0.0...lib-2.0.1) (2026-04-19)


### Bug Fixes

* revert 0976d999e4a50c14459b8a0b39e72434be6d4bfc     ([#483](https://github.com/grafana/pyroscope-rs/issues/483)) ([ad3d032](https://github.com/grafana/pyroscope-rs/commit/ad3d03217a14a18868b8ba21f3dbf4ed844d759a))


### Miscellaneous Chores

* **deps:** lock file maintenance ([#467](https://github.com/grafana/pyroscope-rs/issues/467)) ([09411da](https://github.com/grafana/pyroscope-rs/commit/09411daca91120c4863983273863c55b02b4dd89))
* **deps:** lock file maintenance ([#478](https://github.com/grafana/pyroscope-rs/issues/478)) ([447d8ee](https://github.com/grafana/pyroscope-rs/commit/447d8eef3621be5b9b09b0b9eca3968bca081c2a))
* **deps:** lock file maintenance ([#498](https://github.com/grafana/pyroscope-rs/issues/498)) ([4072a04](https://github.com/grafana/pyroscope-rs/commit/4072a04626abd98aa18bc6cda37fb0ccc0803f59))
* **deps:** lock file maintenance ([#502](https://github.com/grafana/pyroscope-rs/issues/502)) ([bef3bc3](https://github.com/grafana/pyroscope-rs/commit/bef3bc3ec08b57b74d5d177204118492cdaa50b2))
* **deps:** pin dependencies ([#427](https://github.com/grafana/pyroscope-rs/issues/427)) ([a46830a](https://github.com/grafana/pyroscope-rs/commit/a46830ac9a75a7634d9cc1ecc514a21b5c0f0603))
* **deps:** pin rust docker tag to e8e2bb5 ([#501](https://github.com/grafana/pyroscope-rs/issues/501)) ([c177d5b](https://github.com/grafana/pyroscope-rs/commit/c177d5b8f28041d3956851d93e61be3aebc6d975))
* **deps:** update dtolnay/rust-toolchain digest to 3c5f7ea ([#480](https://github.com/grafana/pyroscope-rs/issues/480)) ([c4f2e7d](https://github.com/grafana/pyroscope-rs/commit/c4f2e7dd1b1234f8870ce0f858f92542aef37c2e))
* **deps:** update dtolnay/rust-toolchain digest to 3c5f7ea ([#500](https://github.com/grafana/pyroscope-rs/issues/500)) ([fc21bda](https://github.com/grafana/pyroscope-rs/commit/fc21bda959bdf5d5d5a44f559a2b9de8072d2fba))
* **deps:** update googleapis/release-please-action digest to 5c625bf ([#509](https://github.com/grafana/pyroscope-rs/issues/509)) ([c347e17](https://github.com/grafana/pyroscope-rs/commit/c347e1775487456b996b87ce4672a20d9b9f4541))
* **deps:** update rust crate env_logger to v0.11.10 ([#490](https://github.com/grafana/pyroscope-rs/issues/490)) ([24fb12d](https://github.com/grafana/pyroscope-rs/commit/24fb12d4c26c9cc167585f3fd93172015864a0e4))
* **deps:** update rust crate libc to v0.2.183 ([#489](https://github.com/grafana/pyroscope-rs/issues/489)) ([b44bac8](https://github.com/grafana/pyroscope-rs/commit/b44bac8f4274882d793e9e9f92ab0ad9fc4692f0))
* **deps:** update rust crate libc to v0.2.185 ([#514](https://github.com/grafana/pyroscope-rs/issues/514)) ([e72f5c6](https://github.com/grafana/pyroscope-rs/commit/e72f5c6e4944e7b2ac949d6dbd3201dc426704d5))
* **deps:** update rust crate libflate to v2.3.0 ([#516](https://github.com/grafana/pyroscope-rs/issues/516)) ([da2835f](https://github.com/grafana/pyroscope-rs/commit/da2835f536771e089635e9fd8b97a860b09b9479))
* **deps:** update rust crate rbspy to 0.43 ([#471](https://github.com/grafana/pyroscope-rs/issues/471)) ([1e524d3](https://github.com/grafana/pyroscope-rs/commit/1e524d38d84dfedc799515cb70ee434ef91a28e6))
* **deps:** update rust crate rbspy to 0.44 ([#477](https://github.com/grafana/pyroscope-rs/issues/477)) ([c7cfe39](https://github.com/grafana/pyroscope-rs/commit/c7cfe39fecd8a0624df5c5d22b709e73747ddb4d))
* **deps:** update rust crate uuid to v1.23.0 ([#481](https://github.com/grafana/pyroscope-rs/issues/481)) ([9c4b53a](https://github.com/grafana/pyroscope-rs/commit/9c4b53aef55b13dc6da99396119e33ec9dc02aa0))
* **deps:** update rust crate uuid to v1.23.1 ([#517](https://github.com/grafana/pyroscope-rs/issues/517)) ([6a89238](https://github.com/grafana/pyroscope-rs/commit/6a89238e7127cb5f3fa0f480ba7447369a21fc12))
* **deps:** update rust-lang/crates-io-auth-action action to v1.0.4 ([#479](https://github.com/grafana/pyroscope-rs/issues/479)) ([f4e08f3](https://github.com/grafana/pyroscope-rs/commit/f4e08f34aa2b14a1e417c005d37f75981940d675))
* **deps:** update rust:trixie docker digest to 652612f ([#510](https://github.com/grafana/pyroscope-rs/issues/510)) ([7f76541](https://github.com/grafana/pyroscope-rs/commit/7f76541afc2a03cd783b0a0627b7a876f18c4918))
* **deps:** update softprops/action-gh-release action to v2.5.2 ([#473](https://github.com/grafana/pyroscope-rs/issues/473)) ([1700be3](https://github.com/grafana/pyroscope-rs/commit/1700be3e34e7351a2f5f030187a2fac1ce1082e9))
* **deps:** update softprops/action-gh-release action to v2.5.3 ([#474](https://github.com/grafana/pyroscope-rs/issues/474)) ([12e34c1](https://github.com/grafana/pyroscope-rs/commit/12e34c109bd0e408dc0401430f4da4b5245a09da))
* **deps:** update softprops/action-gh-release action to v2.6.1 ([#475](https://github.com/grafana/pyroscope-rs/issues/475)) ([209c4c0](https://github.com/grafana/pyroscope-rs/commit/209c4c03ce08fe411046316dc333654fb64ab75b))
* remove FFI code and kindasafe (moved to separate repos) ([#488](https://github.com/grafana/pyroscope-rs/issues/488)) ([35a4c6a](https://github.com/grafana/pyroscope-rs/commit/35a4c6aa0808f0392e39e752d95a91536068ab74))


### Documentation

* fix broken Rust documentation and add doc-test CI ([#484](https://github.com/grafana/pyroscope-rs/issues/484)) ([98ae8a5](https://github.com/grafana/pyroscope-rs/commit/98ae8a595f18946f2edf27544ea6e2bb29724cbf))


### Continuous Integration

* add musl/Alpine to Rust test matrix ([#495](https://github.com/grafana/pyroscope-rs/issues/495)) ([a4b7ad4](https://github.com/grafana/pyroscope-rs/commit/a4b7ad4c9e530576adbbf278b104d65c970d43b0))
* add release-please configuration ([#491](https://github.com/grafana/pyroscope-rs/issues/491)) ([fbb2d8e](https://github.com/grafana/pyroscope-rs/commit/fbb2d8edc7cf400343650e77580464d32369d93d))

## v2.0.0

## Breaking Changes
- `Backend::report()` now returns `ReportBatch` instead of `Vec<Report>` ([#437](https://github.com/grafana/pyroscope-rs/pull/437), [#447](https://github.com/grafana/pyroscope-rs/pull/447))
- New `ReportData` enum replaces the plain `Vec<Report>` in `ReportBatch`, supporting both structured reports (`ReportData::Reports`) and pre-encoded pprof bytes (`ReportData::RawPprof`) ([#447](https://github.com/grafana/pyroscope-rs/pull/447))
- Minimum supported Rust version bumped from 1.64 to 1.66

## New Features
- **Jemalloc memory profiling backend** — new `backend-jemalloc` feature flag enables heap profiling via `jemalloc_pprof`. Use `pyroscope::backend::jemalloc::jemalloc_backend()` to get started ([#378](https://github.com/grafana/pyroscope-rs/pull/378))
- **`ReportBatch` type** — backends now return a `ReportBatch` with a `profile_type` field (e.g. `"process_cpu"`, `"memory"`), enabling multi-profile support ([#437](https://github.com/grafana/pyroscope-rs/pull/437))

## Dependencies
- Updated `pprof` (pprof-pyroscope-fork) to v0.1500.3 ([#407](https://github.com/grafana/pyroscope-rs/pull/407))
- Updated `object` crate to 0.38 ([#430](https://github.com/grafana/pyroscope-rs/pull/430))
- Disabled py-spy default features to exclude CLI dependencies ([#418](https://github.com/grafana/pyroscope-rs/pull/418))
- Added `jemalloc_pprof` 0.8 and `tokio` 1 as workspace dependencies

## v1.0.0
## Breaking Changes
- Removed `auth_token` from Python and Ruby FFI bindings and related code
- Removed `detect_subprocesses` from Python and Ruby configs
- Config constructor now requires app/spy identity and sample rate inputs
- Removed support for collapsed format
- Removed global tags from ruleset

## New Features
- Integrated pprof-rs backend into main crate behind optional `backend-pprof-rs` feature
- Switched to push API (from `/ingest` to `/push`)
- Generated push API protos
- Added `ThreadId` type
- Added `rustls-no-provider` TLS feature

## Bug Fixes / Improvements
- Unified signal logic
- Report cleanup functions
- Optimized ruleset
- Removed obscure thread id hash check
- Ruby: inline thread_id crate; remove detect_subprocess
- Dependency updates (reqwest 0.13, prost 0.14, thiserror 2.0, serde_json 1.0.115, uuid 1.20, libflate 2.1)

## v0.5.4
## New Features
- Add report transfromation function which allows changing the report before
  sending it to the Pyroscope Server.
- Add Gzip support.

## Bug Fixes
- Use URL Builder. ([786c89b](https://github.com/pyroscope-io/pyroscope-rs/commit/786c89bb99839c45778410012a6da60267d395df))

## v0.5.3
## New Features
- Add BackendConfig to make reporting of pid, thread_id and thread_name
  optional. 
- Backends can add a suffix to the "application_name"

## Bug Fixes
- **main**: fixed an obsecure bug when counting stacktraces ([Abid Omar](https://github.com/pyroscope-io/pyroscope-rs/commit/bdecaa13aeae3ce7d4c3d97f88bdd104ec35e7c5))

## v0.5.2
## New features
- Authentication Token support

## API Changes
- use rust-tls instead of openssl

## v0.5.1
## API Changes
- Backend shutdown bug
- Docs update

## v0.5.0
## API Changes
- New API for building, starting and stopping the profiling agent.
- Backend supports reporting multiple threads.
- Tagging within local thread-scope

## v0.4.0
## API Changes
- Backend now support passing a configuration struct.
- TimerSignal enum
- pprof-rs backend is split into a different package. It has to be imported manually.

## What's Changed
* fix: avoid binding two unrelated vars to the same type by @drahnr in https://github.com/pyroscope-io/pyroscope-rs/pull/18
* avoid almost all unwraps by @drahnr in https://github.com/pyroscope-io/pyroscope-rs/pull/14
* use more features of `thiserror` by @drahnr in https://github.com/pyroscope-io/pyroscope-rs/pull/11
* introduce LOG_TAGs, avoid repetitive prefixes by @drahnr in https://github.com/pyroscope-io/pyroscope-rs/pull/10
* allow configurable accumulation_cycle by @drahnr in https://github.com/pyroscope-io/pyroscope-rs/pull/21
* Add CI Targets by @omarabid in https://github.com/pyroscope-io/pyroscope-rs/pull/22
* 0.4.0 release by @omarabid in https://github.com/pyroscope-io/pyroscope-rs/pull/23

## New Contributors
* @drahnr made their first contribution in https://github.com/pyroscope-io/pyroscope-rs/pull/18

**Full Changelog**: https://github.com/pyroscope-io/pyroscope-rs/compare/0.3.1...lib-0.4.0

## v0.3.1
Minor release with bug fixes.

## Bug Fixes
- **session**: avoid breaking SessionManager if request fails ([Abid Omar](https://github.com/pyroscope-io/pyroscope-rs/commit/1254bcc9a3b0d76b7adbeb82ba21f33b875c0b39))
- **typo**: variable name typo ([Abid Omar](https://github.com/pyroscope-io/pyroscope-rs/commit/0d8caffbe7855bec8158333dba2923cd07286a5f))
- **pprof**: fix #12 ([Abid Omar](https://github.com/pyroscope-io/pyroscope-rs/commit/936d3d99a2cc82812bc8251fd2fbf8152a87d4cb))
- **copyright**: fix #13 ([Abid Omar](https://github.com/pyroscope-io/pyroscope-rs/commit/b8eaf13137810df932e1b70e33b3ad3e25b65ece))

## Code Refactoring
- **option**: replace unwrap for various Options ([Abid Omar](https://github.com/pyroscope-io/pyroscope-rs/commit/3fd4e794d74523855c66f65c0b7fc8ff9dfe4604))
- **time**: add get_time_range ([Abid Omar](https://github.com/pyroscope-io/pyroscope-rs/commit/a6d4dbcef494b2bfe8016a817201499937cf3528))

## v0.3.0
First stable release

## v0.0.2-alpha
Second beta release

## v0.0.1-alpha
Initial beta release
