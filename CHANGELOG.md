# Changelog

All notable changes to this project will be documented in this file.

## [0.19.1](https://github.com/inference-gateway/rust-adk/compare/0.19.0...0.19.1) (2026-12-07)

### ♻️ Improvements

* inherit root crate dependency pins from workspace ([#266](https://github.com/inference-gateway/rust-adk/issues/266)) ([654c03c](https://github.com/inference-gateway/rust-adk/commit/654c03c125f7ed3ada555c10b3cf87e152e73c4e))
* let errors.rs own the JSON-RPC message per error code ([#268](https://github.com/inference-gateway/rust-adk/issues/268)) ([167de0c](https://github.com/inference-gateway/rust-adk/commit/167de0c2b3700ab83f94aad48f62b1b185d0b57d))
* reuse one reqwest client for push notifications ([#267](https://github.com/inference-gateway/rust-adk/issues/267)) ([6cdea4b](https://github.com/inference-gateway/rust-adk/commit/6cdea4bbd9122ce319abfa93ac0891aa2db3d5e6))

### 👷 CI

* **release:** bump semantic-release to 26.0.1 on node 26 ([#269](https://github.com/inference-gateway/rust-adk/issues/269)) ([07d0934](https://github.com/inference-gateway/rust-adk/commit/07d0934fa1741b82fef5bafe9ec0bffa1fe782d1))

### 🔧 Miscellaneous

* **deps:** bump flox dependencies to latest ([#260](https://github.com/inference-gateway/rust-adk/issues/260)) ([755ef9c](https://github.com/inference-gateway/rust-adk/commit/755ef9c99ef02506a1df40c8f1d21b789bbb572b))
* **deps:** bump the cargo group with 6 updates ([#265](https://github.com/inference-gateway/rust-adk/issues/265)) ([77044e5](https://github.com/inference-gateway/rust-adk/commit/77044e5e1df51d8adf80edf5821be1c5f1c8a1a4))
* **deps:** bump the github-actions group with 2 updates ([#264](https://github.com/inference-gateway/rust-adk/issues/264)) ([244332c](https://github.com/inference-gateway/rust-adk/commit/244332cf8dc3c6c08ef9f8389c988fcf1d7107d4))

## [0.19.0](https://github.com/inference-gateway/rust-adk/compare/0.18.2...0.19.0) (2026-12-05)

### ✨ Features

* sync generated types with schemas v1.14.1 ([#254](https://github.com/inference-gateway/rust-adk/issues/254)) ([9fb5253](https://github.com/inference-gateway/rust-adk/commit/9fb5253d01b47900cecc974d36428bb7937740c6))

### 👷 CI

* align Dependabot schedule and grouping ([#250](https://github.com/inference-gateway/rust-adk/issues/250)) ([98002ff](https://github.com/inference-gateway/rust-adk/commit/98002ff6577d44d5d23a90f88881087d03dc278d))
* set up orchestrators from repos.yaml ([#253](https://github.com/inference-gateway/rust-adk/issues/253)) ([a8df3c5](https://github.com/inference-gateway/rust-adk/commit/a8df3c5a09c71f1530a5932a14ba2ad6621cace3))

### 📚 Documentation

* refresh AGENTS.md with schemas-sync and TCK notes ([#255](https://github.com/inference-gateway/rust-adk/issues/255)) ([b06de45](https://github.com/inference-gateway/rust-adk/commit/b06de45c5632ba900c439a6ee12e1bbe6dbd8184))
* sync generated types with schemas v1.15.1 ([#259](https://github.com/inference-gateway/rust-adk/issues/259)) ([cc2bcf4](https://github.com/inference-gateway/rust-adk/commit/cc2bcf4009b1d200e813a7327cca1935ad196e4b))

### 🔧 Miscellaneous

* **deps:** bump actions-rust-lang/setup-rust-toolchain ([#246](https://github.com/inference-gateway/rust-adk/issues/246)) ([120261d](https://github.com/inference-gateway/rust-adk/commit/120261dee005479f6aca1fc766e9b56f4a31b6df))
* **deps:** bump claude-code 2.1.308 -> 2.1.318 ([#245](https://github.com/inference-gateway/rust-adk/issues/245)) ([1ae7698](https://github.com/inference-gateway/rust-adk/commit/1ae7698f80b5c1f60c2332787764b55fc5d3ca87))
* **deps:** bump flox dependencies to latest ([#248](https://github.com/inference-gateway/rust-adk/issues/248)) ([8b055e8](https://github.com/inference-gateway/rust-adk/commit/8b055e8d1bf5e14c74482c2be25aca6b8818bdf7))
* **deps:** bump flox dependencies to latest ([#249](https://github.com/inference-gateway/rust-adk/issues/249)) ([1b91e01](https://github.com/inference-gateway/rust-adk/commit/1b91e010158a8e160ea1c6356c3842a7085e88f4))
* **deps:** bump the cargo group with 4 updates ([#252](https://github.com/inference-gateway/rust-adk/issues/252)) ([298d19e](https://github.com/inference-gateway/rust-adk/commit/298d19e544abb9346536b29e5950c0482d1c9f61))
* **deps:** bump the cargo group with 5 updates ([#251](https://github.com/inference-gateway/rust-adk/issues/251)) ([92c2b6e](https://github.com/inference-gateway/rust-adk/commit/92c2b6e4c119bdbeed92b805a2e96152e38afa05))
* **deps:** bump the cargo group with 6 updates ([#247](https://github.com/inference-gateway/rust-adk/issues/247)) ([012b2ae](https://github.com/inference-gateway/rust-adk/commit/012b2ae3757d0586b19ce0c5cc3bfe15a7747906))
* **deps:** bump the cargo group with 7 updates ([#257](https://github.com/inference-gateway/rust-adk/issues/257)) ([2b61a9f](https://github.com/inference-gateway/rust-adk/commit/2b61a9f284f8bb36166728f499625a8d460159be))
* **deps:** bump the cargo group with 7 updates ([#258](https://github.com/inference-gateway/rust-adk/issues/258)) ([351f65d](https://github.com/inference-gateway/rust-adk/commit/351f65dcacfbe4fda001e798bfd179f8c83b144f))
* **deps:** bump the github-actions group with 2 updates ([#256](https://github.com/inference-gateway/rust-adk/issues/256)) ([7a34c66](https://github.com/inference-gateway/rust-adk/commit/7a34c66f51d32e2b553897670fe2d3f710b548e5))

## [0.18.2](https://github.com/inference-gateway/rust-adk/compare/0.18.1...0.18.2) (2026-11-10)

### 🔧 Miscellaneous

* **deps:** bump astral-sh/setup-uv ([#243](https://github.com/inference-gateway/rust-adk/issues/243)) ([8abb508](https://github.com/inference-gateway/rust-adk/commit/8abb50873b816547b09d65fd1e5676a2780c5c97))
* **deps:** bump the cargo group with 5 updates ([#244](https://github.com/inference-gateway/rust-adk/issues/244)) ([bf30644](https://github.com/inference-gateway/rust-adk/commit/bf30644db38cf44b137352f09525447d0a0683ac))

## [0.18.1](https://github.com/inference-gateway/rust-adk/compare/0.18.0...0.18.1) (2026-11-03)

### ♻️ Improvements

* **artifacts:** replace MinIO artifact storage with a vendor-neutral S3 provider running RustFS ([#242](https://github.com/inference-gateway/rust-adk/issues/242)) ([939ef39](https://github.com/inference-gateway/rust-adk/commit/939ef392c73bff1485ddb9131d09f55ae79a21a6))

### 👷 CI

* **release:** label issues and PRs shipped in an rc with rc ([#240](https://github.com/inference-gateway/rust-adk/issues/240)) ([8f2c4d4](https://github.com/inference-gateway/rust-adk/commit/8f2c4d450a4cdeab68e049e50bd7ccc564c61b64))

### 🔧 Miscellaneous

* **deps:** bump actions/create-github-app-token ([#235](https://github.com/inference-gateway/rust-adk/issues/235)) ([26415be](https://github.com/inference-gateway/rust-adk/commit/26415be4a587e5566c89950a1498b619d683df8e))
* **deps:** bump claude-code 2.1.285 -> 2.1.289 ([#228](https://github.com/inference-gateway/rust-adk/issues/228)) ([8cdb739](https://github.com/inference-gateway/rust-adk/commit/8cdb739f567c603bb40840221da86f7ac74639ee))
* **deps:** bump claude-code 2.1.289 -> 2.1.296 ([#233](https://github.com/inference-gateway/rust-adk/issues/233)) ([29b4239](https://github.com/inference-gateway/rust-adk/commit/29b4239457a201c55bc44c57fa294778c2fca7a6))
* **deps:** bump claude-code 2.1.296 -> 2.1.308 ([#237](https://github.com/inference-gateway/rust-adk/issues/237)) ([83d7f90](https://github.com/inference-gateway/rust-adk/commit/83d7f90a07e111524a977a071fbbe352ae2c5efe))
* **deps:** bump infer CLI v0.221.1 -> v0.226.0 ([#229](https://github.com/inference-gateway/rust-adk/issues/229)) ([a365578](https://github.com/inference-gateway/rust-adk/commit/a3655786378c1dfe3793d1cb24ef1bf4f1f2db63))
* **deps:** bump infer CLI v0.226.0 -> v0.231.1 ([#234](https://github.com/inference-gateway/rust-adk/issues/234)) ([c93830b](https://github.com/inference-gateway/rust-adk/commit/c93830b6d8bf4849e6ef3421daf7fd9ec123d057))
* **deps:** bump the cargo group with 10 updates ([#232](https://github.com/inference-gateway/rust-adk/issues/232)) ([9f5e4f5](https://github.com/inference-gateway/rust-adk/commit/9f5e4f51cf20304a463f1951ad0d0a25011aa3f5))
* **deps:** bump the cargo group with 6 updates ([#230](https://github.com/inference-gateway/rust-adk/issues/230)) ([b676c38](https://github.com/inference-gateway/rust-adk/commit/b676c38e26e43953252092965df7599c356b83aa))
* **deps:** bump the cargo group with 6 updates ([#236](https://github.com/inference-gateway/rust-adk/issues/236)) ([40e7789](https://github.com/inference-gateway/rust-adk/commit/40e77890b877ed3dd5a2bfa9870d195d30efbeba))
* **deps:** bump the cargo group with 7 updates ([#239](https://github.com/inference-gateway/rust-adk/issues/239)) ([d47b8c8](https://github.com/inference-gateway/rust-adk/commit/d47b8c865ffb89832d60393bd7a0c18e41262b82))
* **deps:** bump the github-actions group with 2 updates ([#231](https://github.com/inference-gateway/rust-adk/issues/231)) ([a161707](https://github.com/inference-gateway/rust-adk/commit/a1617073c108f13ae87f9a9c4c121700ad902112))
* **deps:** bump the github-actions group with 2 updates ([#238](https://github.com/inference-gateway/rust-adk/issues/238)) ([95465ba](https://github.com/inference-gateway/rust-adk/commit/95465baf45b8158170c374bcd872a7f0d0b628d4))

## [0.18.0](https://github.com/inference-gateway/rust-adk/compare/0.17.1...0.18.0) (2026-10-04)

### ✨ Features

* **server:** publish task usage as an A2A extension ([#227](https://github.com/inference-gateway/rust-adk/issues/227)) ([d244b43](https://github.com/inference-gateway/rust-adk/commit/d244b43150116d2ff0587b7bb581915b2399c365)), references [inference-gateway/cli#1526](https://github.com/inference-gateway/cli/issues/1526)

### 📚 Documentation

* **agents:** add code readability guidelines ([#222](https://github.com/inference-gateway/rust-adk/issues/222)) ([41d9b80](https://github.com/inference-gateway/rust-adk/commit/41d9b80e693a128498d8168724cdf5c69bd3973c))
* align health, mTLS and TOC docs with code ([#224](https://github.com/inference-gateway/rust-adk/issues/224)) ([935e7db](https://github.com/inference-gateway/rust-adk/commit/935e7dbc08367739e497ee51816e602e5a288990))
* **readme:** correct push notification delivery docs ([#223](https://github.com/inference-gateway/rust-adk/issues/223)) ([ae7106e](https://github.com/inference-gateway/rust-adk/commit/ae7106ef14d5c921a24613d68a969e5d66f961fb))
* **readme:** fix inert and unapplied config knobs ([#225](https://github.com/inference-gateway/rust-adk/issues/225)) ([40ae2da](https://github.com/inference-gateway/rust-adk/commit/40ae2da3dbd1d8509d13128cb52e3ba9098d6a80))
* **readme:** fix install pin and v1.0.1 type snippets ([#226](https://github.com/inference-gateway/rust-adk/issues/226)) ([5ecd0f9](https://github.com/inference-gateway/rust-adk/commit/5ecd0f98958a36bd710adca64b03f2d77b78888a))

## [0.17.1](https://github.com/inference-gateway/rust-adk/compare/0.17.0...0.17.1) (2026-10-03)

### 🐛 Bug Fixes

* **server:** reject credentials in the advertised agent card url ([#217](https://github.com/inference-gateway/rust-adk/issues/217)) ([24cf8ef](https://github.com/inference-gateway/rust-adk/commit/24cf8ef19d8574c927ab33d07760847bfa66d03a)), closes [#216](https://github.com/inference-gateway/rust-adk/issues/216)

## [0.17.0](https://github.com/inference-gateway/rust-adk/compare/0.16.2...0.17.0) (2026-10-03)

### ✨ Features

* close the a2a v1.0.1 gaps the tck finds ([#202](https://github.com/inference-gateway/rust-adk/issues/202)) ([21a9e4d](https://github.com/inference-gateway/rust-adk/commit/21a9e4d113b586d2a29207eba4e7b53440f97b50))

### ♻️ Improvements

* add TaskStatus::now constructor ([#209](https://github.com/inference-gateway/rust-adk/issues/209)) ([2c02d93](https://github.com/inference-gateway/rust-adk/commit/2c02d935a05dc7624aa3a811bb2660b15284b4c3))
* **artifacts:** scope paths and retention by contextId ([#215](https://github.com/inference-gateway/rust-adk/issues/215)) ([2056355](https://github.com/inference-gateway/rust-adk/commit/2056355654e13bfea9bc6f19dfc6a1a04fd6c75e))
* drop rustls-pemfile for pki-types PemObject ([#210](https://github.com/inference-gateway/rust-adk/issues/210)) ([3cab09a](https://github.com/inference-gateway/rust-adk/commit/3cab09a923ab9cad22d1f3d2b4d83e3d3946b5e8))
* extract json-rpc envelope helpers into errors.rs ([#211](https://github.com/inference-gateway/rust-adk/issues/211)) ([77dd3f6](https://github.com/inference-gateway/rust-adk/commit/77dd3f689a3893911abd4de359d72df40a1c9180))
* share sse stream setup in protocol handlers ([#208](https://github.com/inference-gateway/rust-adk/issues/208)) ([e5f0535](https://github.com/inference-gateway/rust-adk/commit/e5f053569f526c6f0c2fd789519dba073ff931b9))

### 🐛 Bug Fixes

* **artifacts:** treat retention cap 0 as unlimited ([#213](https://github.com/inference-gateway/rust-adk/issues/213)) ([4f90513](https://github.com/inference-gateway/rust-adk/commit/4f90513b380e20dca6f51619e7e22c2688dccf73))

### ✅ Miscellaneous

* run the a2a tck in ci against a rust system under test ([#201](https://github.com/inference-gateway/rust-adk/issues/201)) ([05705f4](https://github.com/inference-gateway/rust-adk/commit/05705f47c13fba6d37c8513c36910269a613863e)), closes [#199](https://github.com/inference-gateway/rust-adk/issues/199), references [#200](https://github.com/inference-gateway/rust-adk/issues/200)

## [0.16.2](https://github.com/inference-gateway/rust-adk/compare/0.16.1...0.16.2) (2026-10-03)

### 🐛 Bug Fixes

* accept proto field names and unknown params in JSON-RPC requests ([#196](https://github.com/inference-gateway/rust-adk/issues/196)) ([04092c0](https://github.com/inference-gateway/rust-adk/commit/04092c068d99c95625a2f9a1ff7e9497479edd4b))
* default agent url to the server's own /a2a endpoint ([#195](https://github.com/inference-gateway/rust-adk/issues/195)) ([0ff96a2](https://github.com/inference-gateway/rust-adk/commit/0ff96a208e76eab4d79e16b37251c18e4a01c8ce))
* honor task cancellation and repair the examples ([#198](https://github.com/inference-gateway/rust-adk/issues/198)) ([510c304](https://github.com/inference-gateway/rust-adk/commit/510c30457edf6113af66c7c97176382ab6ba0170))
* reject push config methods when card disables them ([#194](https://github.com/inference-gateway/rust-adk/issues/194)) ([fd9a19e](https://github.com/inference-gateway/rust-adk/commit/fd9a19e463ac49dfba7a70d9c03e3041a90eb40e))

## [0.16.1](https://github.com/inference-gateway/rust-adk/compare/0.16.0...0.16.1) (2026-10-03)

### 🐛 Bug Fixes

* close the a2a v1.0.1 json-rpc protocol gaps found by the tck ([#190](https://github.com/inference-gateway/rust-adk/issues/190)) ([09d521c](https://github.com/inference-gateway/rust-adk/commit/09d521ce40b8cb59b1add8cfb84909bb9535f6ab)), references [#189](https://github.com/inference-gateway/rust-adk/issues/189)

### 🔧 Miscellaneous

* **deps:** bump xxhash-rust from 0.8.15 to 0.8.19 ([#188](https://github.com/inference-gateway/rust-adk/issues/188)) ([6974123](https://github.com/inference-gateway/rust-adk/commit/69741239db1a2943c50f9149b1713f27db175eb8))

## [0.16.0](https://github.com/inference-gateway/rust-adk/compare/0.15.0...0.16.0) (2026-10-03)

### ✨ Features

* rename a2a json-rpc methods to the v1.0.1 names ([#187](https://github.com/inference-gateway/rust-adk/issues/187)) ([95276cd](https://github.com/inference-gateway/rust-adk/commit/95276cd99560a1a25fd3f4b519fca072e9c74fd5)), closes [#185](https://github.com/inference-gateway/rust-adk/issues/185)

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.283 -> 2.1.285 ([#184](https://github.com/inference-gateway/rust-adk/issues/184)) ([b0b2a73](https://github.com/inference-gateway/rust-adk/commit/b0b2a73ecf1d1748e8fd2317fe762bf1a8fd52e6))

## [0.15.0](https://github.com/inference-gateway/rust-adk/compare/0.14.0...0.15.0) (2026-10-01)

### ✨ Features

* add schemas-sync task and workflow caller ([#180](https://github.com/inference-gateway/rust-adk/issues/180)) ([ba1fea1](https://github.com/inference-gateway/rust-adk/commit/ba1fea1d4dfe17e517ade60242779e8529b3aba9))

### ♻️ Improvements

* migrate to a2a v1.0.1 types ([#182](https://github.com/inference-gateway/rust-adk/issues/182)) ([a461058](https://github.com/inference-gateway/rust-adk/commit/a46105853af5ec287b88a3f6dcaf489199569b16))

### 📚 Documentation

* **agents:** add code readability guidelines ([#175](https://github.com/inference-gateway/rust-adk/issues/175)) ([cebb0d1](https://github.com/inference-gateway/rust-adk/commit/cebb0d1f27d6ada545df0ea0e5dc742163558392))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.280 -> 2.1.283 ([#176](https://github.com/inference-gateway/rust-adk/issues/176)) ([bd256b7](https://github.com/inference-gateway/rust-adk/commit/bd256b7e8eddc3795ed56400b5444a94d1473aa5))
* **deps:** bump infer CLI v0.208.0 -> v0.218.0 ([#177](https://github.com/inference-gateway/rust-adk/issues/177)) ([0037520](https://github.com/inference-gateway/rust-adk/commit/003752080474b7244f807845d055ab4f663e7f42))
* **deps:** bump infer CLI v0.218.0 -> v0.221.1 ([#179](https://github.com/inference-gateway/rust-adk/issues/179)) ([2d0e40f](https://github.com/inference-gateway/rust-adk/commit/2d0e40fbf2ead50a3bc7534b640fdd8a68605fd2))
* **deps:** bump the cargo group with 5 updates ([#178](https://github.com/inference-gateway/rust-adk/issues/178)) ([362827b](https://github.com/inference-gateway/rust-adk/commit/362827ba5382cea7d92dfaac23f011232e5c52d9))

## [0.14.0](https://github.com/inference-gateway/rust-adk/compare/0.13.0...0.14.0) (2026-09-26)

### ✨ Features

* regenerate a2a types from fixed schema ([#174](https://github.com/inference-gateway/rust-adk/issues/174)) ([8684524](https://github.com/inference-gateway/rust-adk/commit/8684524a6c95aa790eebc3c4571bdcbc85ed933d)), closes [#173](https://github.com/inference-gateway/rust-adk/issues/173), references [inference-gateway/schemas#255](https://github.com/inference-gateway/schemas/issues/255)

## [0.13.0](https://github.com/inference-gateway/rust-adk/compare/0.12.1...0.13.0) (2026-09-26)

### ⚠ BREAKING CHANGES

* AgentConfig::temperature, AgentBuilder::with_temperature
  and A2A_AGENT_CLIENT_TEMPERATURE are removed - inference-gateway-sdk
  exposes no temperature knob (checked 0.22.0 and the latest 0.27.2), so
  the setting could never take effect.

  * Apply suggestion from @edenreich

### ✨ Features

* forward image file parts to vision models ([#171](https://github.com/inference-gateway/rust-adk/issues/171)) ([5c2cc59](https://github.com/inference-gateway/rust-adk/commit/5c2cc595159c549611b787ca9dd67955688ee9cb))
* restore agent temperature on sdk with_temperature ([#172](https://github.com/inference-gateway/rust-adk/issues/172)) ([20f2d95](https://github.com/inference-gateway/rust-adk/commit/20f2d9580cf6af6e994e5e61f7675d6d28c9ef4b))

### 🐛 Bug Fixes

* wire ignored agent llm settings, drop dead temperature knob ([#168](https://github.com/inference-gateway/rust-adk/issues/168)) ([1661937](https://github.com/inference-gateway/rust-adk/commit/1661937c0dd1629cd7d7bcaea9efb934daf6d5e4))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#156](https://github.com/inference-gateway/rust-adk/issues/156)) ([476b5ea](https://github.com/inference-gateway/rust-adk/commit/476b5eae5c7de4cdbbdd02b9ef9e64f1652728e2))

### 📚 Documentation

* correct artifacts config loading and emitters ([#164](https://github.com/inference-gateway/rust-adk/issues/164)) ([0a0a3bc](https://github.com/inference-gateway/rust-adk/commit/0a0a3bcd8c2cf427be73c706aa8043bd6b0d71e0))
* correct message/stream and extended card docs ([#166](https://github.com/inference-gateway/rust-adk/issues/166)) ([4a02332](https://github.com/inference-gateway/rust-adk/commit/4a023328c4005bf5d85092a51d4cf544b4ebd00b))
* drop config vars the crate never reads ([#165](https://github.com/inference-gateway/rust-adk/issues/165)) ([53dbf76](https://github.com/inference-gateway/rust-adk/commit/53dbf7604e9ca47e121d36b2d78dee59a9ecae4e))
* fix stale quick start version, MSRV and snippets ([#167](https://github.com/inference-gateway/rust-adk/issues/167)) ([eea8c6d](https://github.com/inference-gateway/rust-adk/commit/eea8c6d53f532fef72e24c43ef0c44e20494fa24))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.278 -> 2.1.280 ([#157](https://github.com/inference-gateway/rust-adk/issues/157)) ([45ad66f](https://github.com/inference-gateway/rust-adk/commit/45ad66f7a1ad26ca97dce6fe4be3da2fa4b3cff6))
* **deps:** bump infer CLI v0.205.3 -> v0.208.0 ([#158](https://github.com/inference-gateway/rust-adk/issues/158)) ([308ad9f](https://github.com/inference-gateway/rust-adk/commit/308ad9f6481d1c367f161e240a2fc6a1b28db168))

## [0.12.1](https://github.com/inference-gateway/rust-adk/compare/0.12.0...0.12.1) (2026-09-23)

### 📚 Documentation

* refine AGENTS.md guidance for coding agents ([#152](https://github.com/inference-gateway/rust-adk/issues/152)) ([53a549f](https://github.com/inference-gateway/rust-adk/commit/53a549f7ac19071d4011d229d33298c88cd65251))

### 🔧 Miscellaneous

* **deps:** bump actions-rust-lang/setup-rust-toolchain ([#150](https://github.com/inference-gateway/rust-adk/issues/150)) ([f723409](https://github.com/inference-gateway/rust-adk/commit/f7234091c485091e0fd3c5231ed7da333fb0cab1))
* **deps:** bump claude-code 2.1.266 -> 2.1.278 ([#153](https://github.com/inference-gateway/rust-adk/issues/153)) ([d766ee6](https://github.com/inference-gateway/rust-adk/commit/d766ee6e840b662b54266ea09acdc160cec4280b))
* **deps:** bump infer CLI v0.192.0 -> v0.205.3 ([#154](https://github.com/inference-gateway/rust-adk/issues/154)) ([17985fb](https://github.com/inference-gateway/rust-adk/commit/17985fb6c9173874424d37be6b40f8b43f5e9afd))
* **deps:** bump the cargo group with 11 updates ([#151](https://github.com/inference-gateway/rust-adk/issues/151)) ([85c3c8b](https://github.com/inference-gateway/rust-adk/commit/85c3c8bb103bbc419f778c2bd1c40cf53b4c8d21))
* **deps:** bump the cargo group with 8 updates ([#155](https://github.com/inference-gateway/rust-adk/issues/155)) ([8a860f5](https://github.com/inference-gateway/rust-adk/commit/8a860f5f6c51656d3daa8d9763a422ce1ffa8513))

## [0.12.0](https://github.com/inference-gateway/rust-adk/compare/0.11.2...0.12.0) (2026-09-16)

### ✨ Features

* **server:** wrap every tool execution in a tool.<name> span ([#148](https://github.com/inference-gateway/rust-adk/issues/148)) ([6bcc3e6](https://github.com/inference-gateway/rust-adk/commit/6bcc3e6a3701397158c7d4a244a51a78268ed5f4)), references [inference-gateway/adk#305](https://github.com/inference-gateway/adk/issues/305)

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#138](https://github.com/inference-gateway/rust-adk/issues/138)) ([059e82d](https://github.com/inference-gateway/rust-adk/commit/059e82d383e265b2c297d0ec41f53f585cc8faab))

### 📚 Documentation

* add AGENTS.md following the agents.md standard ([#140](https://github.com/inference-gateway/rust-adk/issues/140)) ([500df36](https://github.com/inference-gateway/rust-adk/commit/500df3693fefe43129637ae8de335cecba2839a4))
* keep AGENTS.md ASCII-safe so agent file readers accept it ([#141](https://github.com/inference-gateway/rust-adk/issues/141)) ([1e9810a](https://github.com/inference-gateway/rust-adk/commit/1e9810ab71c7f0637860208c59519246d4565b0f))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.201 -> 2.1.238 ([#137](https://github.com/inference-gateway/rust-adk/issues/137)) ([166f4bf](https://github.com/inference-gateway/rust-adk/commit/166f4bfb26089d03559348fe179b3192d6e84e34))
* **deps:** bump claude-code 2.1.238 -> 2.1.245 ([#143](https://github.com/inference-gateway/rust-adk/issues/143)) ([a2fc19d](https://github.com/inference-gateway/rust-adk/commit/a2fc19dbf9514eed31af7baa9a5d46b647a9da63))
* **deps:** bump claude-code 2.1.245 -> 2.1.266 ([#145](https://github.com/inference-gateway/rust-adk/issues/145)) ([0af8db6](https://github.com/inference-gateway/rust-adk/commit/0af8db6f42ca1f098ad4c2cd70d04a4d7baf478e))
* **deps:** bump infer CLI v0.164.0 -> v0.183.0 ([#139](https://github.com/inference-gateway/rust-adk/issues/139)) ([0559d6f](https://github.com/inference-gateway/rust-adk/commit/0559d6f1b1e1f06f141055aac2df68dde8c92de0))
* **deps:** bump infer CLI v0.183.0 -> v0.192.0 ([#146](https://github.com/inference-gateway/rust-adk/issues/146)) ([3a9c044](https://github.com/inference-gateway/rust-adk/commit/3a9c044377bf54866b39d3c83d229c94fea89249))
* **deps:** bump the cargo group with 10 updates ([#144](https://github.com/inference-gateway/rust-adk/issues/144)) ([c44da63](https://github.com/inference-gateway/rust-adk/commit/c44da63970f32afad79cf475a25a68ef5af3fe01))
* **deps:** bump the cargo group with 8 updates ([#136](https://github.com/inference-gateway/rust-adk/issues/136)) ([b1e74c4](https://github.com/inference-gateway/rust-adk/commit/b1e74c499c2f2ee739afd5b0b4539324f2bb1740))
* **deps:** bump the cargo group with 9 updates ([#142](https://github.com/inference-gateway/rust-adk/issues/142)) ([37b1bf4](https://github.com/inference-gateway/rust-adk/commit/37b1bf4ac97d0b5c1c1d983f1c177c6a0949eef5))

## [0.11.2](https://github.com/inference-gateway/rust-adk/compare/0.11.1...0.11.2) (2026-08-26)

### 🐛 Bug Fixes

* **auth:** require full OIDC config and always validate the JWT audience ([#135](https://github.com/inference-gateway/rust-adk/issues/135)) ([30d51aa](https://github.com/inference-gateway/rust-adk/commit/30d51aa8f644f7e0e59b32156fcd7d3cedb1a8c7))

## [0.11.1](https://github.com/inference-gateway/rust-adk/compare/0.11.0...0.11.1) (2026-08-26)

### 🐛 Bug Fixes

* **config:** align enable env vars with the Go ADK's *_ENABLED naming ([#134](https://github.com/inference-gateway/rust-adk/issues/134)) ([257bf0a](https://github.com/inference-gateway/rust-adk/commit/257bf0af1bcf71e34162a6cd866e07f6bfbc38be)), closes [#282](https://github.com/inference-gateway/rust-adk/issues/282)

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#128](https://github.com/inference-gateway/rust-adk/issues/128)) ([5a5f152](https://github.com/inference-gateway/rust-adk/commit/5a5f15253c9adddb0086e6bf36dd02322d655d57))
* **claude:** centralize claude.yml via reusable workflow ([#129](https://github.com/inference-gateway/rust-adk/issues/129)) ([552fdaa](https://github.com/inference-gateway/rust-adk/commit/552fdaa909aea648effeb967b20bf904900a9400))

### 🔧 Miscellaneous

* **deps:** bump infer CLI v0.153.1 -> v0.155.0 ([#127](https://github.com/inference-gateway/rust-adk/issues/127)) ([53287bc](https://github.com/inference-gateway/rust-adk/commit/53287bc957cb2ee22861a8b0da54b2907088e11c))
* **deps:** bump infer CLI v0.155.0 -> v0.164.0 ([#131](https://github.com/inference-gateway/rust-adk/issues/131)) ([9a7e1a6](https://github.com/inference-gateway/rust-adk/commit/9a7e1a6ff4698d8e2adb34ec76855efef91c76bb))
* **deps:** bump the cargo group with 11 updates ([#133](https://github.com/inference-gateway/rust-adk/issues/133)) ([fb53053](https://github.com/inference-gateway/rust-adk/commit/fb53053e43bfa35667343aa2672875e0f4317dd5))
* **deps:** bump the cargo group with 8 updates ([#130](https://github.com/inference-gateway/rust-adk/issues/130)) ([46e59f8](https://github.com/inference-gateway/rust-adk/commit/46e59f8752a7d3921ac06fc69286e5c10347668c))
* **deps:** bump the cargo group with 8 updates ([#132](https://github.com/inference-gateway/rust-adk/issues/132)) ([61abf96](https://github.com/inference-gateway/rust-adk/commit/61abf966c58625c3523957533b7a9d8d33239482))

## [0.11.0](https://github.com/inference-gateway/rust-adk/compare/0.10.0...0.11.0) (2026-07-30)

### ✨ Features

* **auth:** align card-driven auth flow with adk PR 267 ([#126](https://github.com/inference-gateway/rust-adk/issues/126)) ([eda5aa8](https://github.com/inference-gateway/rust-adk/commit/eda5aa885765fed5bed75ebd71c448e331ecb13b)), closes [#125](https://github.com/inference-gateway/rust-adk/issues/125)

### 🔧 Miscellaneous

* **deps:** bump the cargo group with 7 updates ([#124](https://github.com/inference-gateway/rust-adk/issues/124)) ([089f439](https://github.com/inference-gateway/rust-adk/commit/089f43924c9407a1c8d83ff7525ccfb7f50d46af))

## [0.10.0](https://github.com/inference-gateway/rust-adk/compare/0.9.0...0.10.0) (2026-07-29)

### ✨ Features

* **telemetry:** wire up OTLP trace export behind feature ([#117](https://github.com/inference-gateway/rust-adk/issues/117)) ([2311b7b](https://github.com/inference-gateway/rust-adk/commit/2311b7b90ae0039f99e9e10091c2e6eadf159765))

### ♻️ Improvements

* **config:** wire up or delete dead config knobs ([#116](https://github.com/inference-gateway/rust-adk/issues/116)) ([23c2a8c](https://github.com/inference-gateway/rust-adk/commit/23c2a8c29e1baae849a3f6be47c7c0f249d08651)), closes [#113](https://github.com/inference-gateway/rust-adk/issues/113)

### 🐛 Bug Fixes

* **ci:** update maintainer app ID to client ID in workflows and documentation ([11bafbe](https://github.com/inference-gateway/rust-adk/commit/11bafbedeea8780c5b73ce87ff69e3be7dfc2694))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#114](https://github.com/inference-gateway/rust-adk/issues/114)) ([745474f](https://github.com/inference-gateway/rust-adk/commit/745474f7e4fe77606f88f2cf945c0b100e5391da))
* **claude:** centralize claude.yml via reusable workflow ([#115](https://github.com/inference-gateway/rust-adk/issues/115)) ([9a9224d](https://github.com/inference-gateway/rust-adk/commit/9a9224d0f6896364ffcd8e9b5a5dd3f38af76d90))
* **claude:** centralize claude.yml via reusable workflow ([#121](https://github.com/inference-gateway/rust-adk/issues/121)) ([4ec8789](https://github.com/inference-gateway/rust-adk/commit/4ec8789a08a1dbd33d7e350b4271b7443f1e9647))
* **claude:** centralize claude.yml via reusable workflow ([#123](https://github.com/inference-gateway/rust-adk/issues/123)) ([095f751](https://github.com/inference-gateway/rust-adk/commit/095f75131dfe7f7198fab84831a5bd2076dd50c6))

### 🔧 Miscellaneous

* **deps:** bump infer CLI v0.147.1 -> v0.153.1 ([#120](https://github.com/inference-gateway/rust-adk/issues/120)) ([6684b31](https://github.com/inference-gateway/rust-adk/commit/6684b3111010f21a563e1a1fef9c7d06de97c250))
* **deps:** bump inference-gateway-sdk from 0.15.0/0.17.0 to 0.19.0 ([#122](https://github.com/inference-gateway/rust-adk/issues/122)) ([0b77b40](https://github.com/inference-gateway/rust-adk/commit/0b77b40e8f13783b0b21fe7fd41f7c7aa2be4f39))
* **deps:** bump opentelemetry_sdk from 0.31.0 to 0.32.1 ([#119](https://github.com/inference-gateway/rust-adk/issues/119)) ([b040936](https://github.com/inference-gateway/rust-adk/commit/b040936925fb8f037cc3ebad245d6cf98dcf54fc))
* **deps:** bump quinn-proto from 0.11.14 to 0.11.16 ([#118](https://github.com/inference-gateway/rust-adk/issues/118)) ([b04d3a5](https://github.com/inference-gateway/rust-adk/commit/b04d3a536e432c381dbe5e2fa4b970266eb9049e))

## [0.9.0](https://github.com/inference-gateway/rust-adk/compare/0.8.0...0.9.0) (2026-07-22)

### ✨ Features

* add optional MCP client with selector tools ([#111](https://github.com/inference-gateway/rust-adk/issues/111)) ([de85390](https://github.com/inference-gateway/rust-adk/commit/de85390f0eda156757ca14413055b864f15c6570))

### 🔧 Miscellaneous

* **deps:** bump actions/checkout in the github-actions group ([#109](https://github.com/inference-gateway/rust-adk/issues/109)) ([b285ede](https://github.com/inference-gateway/rust-adk/commit/b285ede178181d092df801e2077f9f1eba3bccb0))
* **deps:** bump the cargo group with 14 updates ([#110](https://github.com/inference-gateway/rust-adk/issues/110)) ([8993ce1](https://github.com/inference-gateway/rust-adk/commit/8993ce157c977ada62fc8ed4d257d60fb3333512))

## [0.8.0](https://github.com/inference-gateway/rust-adk/compare/0.7.0...0.8.0) (2026-07-18)

### ✨ Features

* add llamacpp provider support ([#107](https://github.com/inference-gateway/rust-adk/issues/107)) ([b81600c](https://github.com/inference-gateway/rust-adk/commit/b81600cb77f7f3dac7a37c60b5cd257c1c9f679a))

### 🔧 Miscellaneous

* **deps:** bump actions/setup-node in the github-actions group ([#103](https://github.com/inference-gateway/rust-adk/issues/103)) ([81f04cd](https://github.com/inference-gateway/rust-adk/commit/81f04cd44a7c59e88108cc08aa9936e91864f421))
* **deps:** bump infer CLI v0.141.0 -> v0.147.1 ([#105](https://github.com/inference-gateway/rust-adk/issues/105)) ([a1e289e](https://github.com/inference-gateway/rust-adk/commit/a1e289e1b94a9e287c9fc0c1ac580597ac7f8b38))
* **deps:** bump the cargo group with 4 updates ([#104](https://github.com/inference-gateway/rust-adk/issues/104)) ([03298f7](https://github.com/inference-gateway/rust-adk/commit/03298f7326a8f770e748e3782e64e7826a558982))
* **release:** update GitHub App credentials to use RELEASER_APP_ID and RELEASER_APP_PRIVATE_KEY ([f0942ce](https://github.com/inference-gateway/rust-adk/commit/f0942ce2f86f9693be4a83d62b447b188e24b7e6))

## [0.7.0](https://github.com/inference-gateway/rust-adk/compare/0.6.0...0.7.0) (2026-07-15)

### ✨ Features

* single-gate trace export via A2A_OTEL_TRACES_EXPORTER ([#102](https://github.com/inference-gateway/rust-adk/issues/102)) ([3106e6b](https://github.com/inference-gateway/rust-adk/commit/3106e6bc6d846f724296687c0519573ff44bb25e)), closes [#101](https://github.com/inference-gateway/rust-adk/issues/101)

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#98](https://github.com/inference-gateway/rust-adk/issues/98)) ([64df6dd](https://github.com/inference-gateway/rust-adk/commit/64df6ddb2010e1c8837e8aa94e241940aa087813))
* **infer:** centralize infer.yml via reusable workflow ([#93](https://github.com/inference-gateway/rust-adk/issues/93)) ([8fc01f0](https://github.com/inference-gateway/rust-adk/commit/8fc01f052fa3518cd42a58938858e3c4f929fe37))
* **infer:** centralize infer.yml via reusable workflow ([#94](https://github.com/inference-gateway/rust-adk/issues/94)) ([c7e565a](https://github.com/inference-gateway/rust-adk/commit/c7e565ab738da9f028bfc38305a1b0f018be57e2))
* **release:** update semantic release and plugins to latest versions with local installation ([af23474](https://github.com/inference-gateway/rust-adk/commit/af23474398e1ce47fe7da0975ffcdc458af8cf6e))
* restrict default workflow token permissions to contents: read ([#92](https://github.com/inference-gateway/rust-adk/issues/92)) ([5dd02f3](https://github.com/inference-gateway/rust-adk/commit/5dd02f3f13c9b469c620c9442cedcce6443653e8))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.197 -> 2.1.201 ([#87](https://github.com/inference-gateway/rust-adk/issues/87)) ([617177a](https://github.com/inference-gateway/rust-adk/commit/617177a016ecc098dcda658cae0973766c6ca53f))
* **deps:** bump claude-code-action v1.0.168 -> v1.0.169 ([#97](https://github.com/inference-gateway/rust-adk/issues/97)) ([ccb58b0](https://github.com/inference-gateway/rust-adk/commit/ccb58b0f18c5adbde0925fb4d647ae2591193b7a))
* **deps:** bump infer CLI v0.130.1 -> v0.133.0, infer-action v0.23.1 -> v0.26.0 ([#88](https://github.com/inference-gateway/rust-adk/issues/88)) ([d8adabe](https://github.com/inference-gateway/rust-adk/commit/d8adabe43d6fb3eaab1d2076edc21dc410da5913))
* **deps:** bump infer CLI v0.133.0 -> v0.133.1, infer-action v0.26.0 -> v0.27.1 ([#89](https://github.com/inference-gateway/rust-adk/issues/89)) ([45f00c1](https://github.com/inference-gateway/rust-adk/commit/45f00c116c61388d0cafca9e4489457a6332a662))
* **deps:** bump infer CLI v0.133.1 -> v0.137.0, infer-action v0.27.1 -> v0.29.0 ([#90](https://github.com/inference-gateway/rust-adk/issues/90)) ([a812430](https://github.com/inference-gateway/rust-adk/commit/a8124307e01ddd94b4770b8f8e9b27a3826a39fb))
* **deps:** bump infer CLI v0.137.0 -> v0.138.0, infer-action v0.29.0 -> v0.30.1 ([#91](https://github.com/inference-gateway/rust-adk/issues/91)) ([a491d34](https://github.com/inference-gateway/rust-adk/commit/a491d348998255a042ed6771028dc2233dd0f991))
* **deps:** bump infer CLI v0.138.0 -> v0.141.0 ([#99](https://github.com/inference-gateway/rust-adk/issues/99)) ([1694ae8](https://github.com/inference-gateway/rust-adk/commit/1694ae89da96fa137b5512b735e2ce6412249875))
* **deps:** bump inference-gateway/.github/.github/workflows/claude.yml ([#95](https://github.com/inference-gateway/rust-adk/issues/95)) ([c8220db](https://github.com/inference-gateway/rust-adk/commit/c8220db741bbe0f8e5922fdf676eea087cbcb3e2))
* **deps:** bump the cargo group with 2 updates ([#96](https://github.com/inference-gateway/rust-adk/issues/96)) ([9746038](https://github.com/inference-gateway/rust-adk/commit/974603824ce3cddab631f8000de9c1f52ede7472))
* **release:** use dynamic GitHub App user details for commit author and committer ([a2768da](https://github.com/inference-gateway/rust-adk/commit/a2768da2db1880dc4f211b1f349a57f7d12f6584))

## [0.6.0](https://github.com/inference-gateway/rust-adk/compare/0.5.0...0.6.0) (2026-07-05)

## [0.5.0](https://github.com/inference-gateway/rust-adk/compare/0.4.3...0.5.0) (2026-06-18)

### ✨ Features

* **artifacts:** Add Artifacts Server support with filesystem backend ([#34](https://github.com/inference-gateway/rust-adk/issues/34)) ([2ed5e9d](https://github.com/inference-gateway/rust-adk/commit/2ed5e9d1caae61ea9d101bd4658cba1a962692ba)), closes [#33](https://github.com/inference-gateway/rust-adk/issues/33)
* attach token usage and execution stats to terminal tasks ([#49](https://github.com/inference-gateway/rust-adk/issues/49)) ([7bae730](https://github.com/inference-gateway/rust-adk/commit/7bae730f895c259a8036cd5a56cdd2fcaa86419d)), closes [#44](https://github.com/inference-gateway/rust-adk/issues/44)

### 👷 CI

* add permissions section to CI workflow ([d109707](https://github.com/inference-gateway/rust-adk/commit/d109707e1151df46ec01a3fa9d5671b480ee1577))
* centralize claude.yml via reusable workflow ([#46](https://github.com/inference-gateway/rust-adk/issues/46)) ([d56183a](https://github.com/inference-gateway/rust-adk/commit/d56183a193261144d9be64c7170c199f5ce967ac))
* centralize claude.yml via reusable workflow ([#50](https://github.com/inference-gateway/rust-adk/issues/50)) ([a29f521](https://github.com/inference-gateway/rust-adk/commit/a29f521724874d72b9ef5a4de428c894f1baede9))
* centralize claude.yml via reusable workflow ([#51](https://github.com/inference-gateway/rust-adk/issues/51)) ([1324389](https://github.com/inference-gateway/rust-adk/commit/1324389e96effc26720f15e618eb69fd2ee0cd00))
* centralize claude.yml via reusable workflow ([#68](https://github.com/inference-gateway/rust-adk/issues/68)) ([8a9cbeb](https://github.com/inference-gateway/rust-adk/commit/8a9cbebb00bf8438f80944e399f9eb62bf77d068))
* centralize infer.yml + bump infer CLI and sync .infer config ([#54](https://github.com/inference-gateway/rust-adk/issues/54)) ([09c2e81](https://github.com/inference-gateway/rust-adk/commit/09c2e81988dc1892c10d6b64b0e3c30e800b0f89))
* centralize infer.yml + sync .infer config ([#53](https://github.com/inference-gateway/rust-adk/issues/53)) ([92a5ad7](https://github.com/inference-gateway/rust-adk/commit/92a5ad70267488f0cc098022a3fc105e2ed3ef78))
* centralize infer.yml via reusable workflow ([#52](https://github.com/inference-gateway/rust-adk/issues/52)) ([c891244](https://github.com/inference-gateway/rust-adk/commit/c89124430fe9e755e96749cb7c3aa38096ba15b0))
* **claude:** Add maintainer skill ([ee20052](https://github.com/inference-gateway/rust-adk/commit/ee20052fcb2509382d49911b66dc21c1002c23b0))
* **claude:** change effort to max ([7d9fe3b](https://github.com/inference-gateway/rust-adk/commit/7d9fe3b06e05df23d31e2f7b34acb981c0adb253))
* **claude:** download all maintainer skill assets ([7184c6c](https://github.com/inference-gateway/rust-adk/commit/7184c6cd02369e613399eed9a9afc79e20a5b73d))
* **claude:** remove system prompt - use default community maintained prompt ([c4868b0](https://github.com/inference-gateway/rust-adk/commit/c4868b00f9324218aa62bb4b572ddf5fea8ae20b))
* **claude:** standardize workflow + task-based branch prefix ([df22f98](https://github.com/inference-gateway/rust-adk/commit/df22f989d63f0168dee38903846321da6939051d))
* **deps:** Bump anthropics/claude-code-action  v1.0.131 -> v1.0.133 ([30220c1](https://github.com/inference-gateway/rust-adk/commit/30220c1ee7d5264e7e091eeb4a525805bc049d58))
* **deps:** Update Claude Code Action to version 1.0.131 ([f186def](https://github.com/inference-gateway/rust-adk/commit/f186deffa65dd41e5fd80a7af50f1d66fa792573))
* **deps:** Update claude-code-action to version 1.0.130 ([97d163d](https://github.com/inference-gateway/rust-adk/commit/97d163d600b3c8819635e7d2f941e012a54dcd9f))
* **deps:** upgrade actions/checkout from v6.0.3 to v7.0.0 across workflows ([d2fdd0b](https://github.com/inference-gateway/rust-adk/commit/d2fdd0b1d4ff252d050ccf795248368ad3d65bdf))
* **infer:** centralize infer.yml + bump infer CLI and sync .infer config ([#55](https://github.com/inference-gateway/rust-adk/issues/55)) ([9a07b00](https://github.com/inference-gateway/rust-adk/commit/9a07b00a3fbfd09977f0c33bedafddf1eb23e123))
* Update task installation method in Claude workflow ([d82e33d](https://github.com/inference-gateway/rust-adk/commit/d82e33d4df792cdf9ac5403d9cfab6c8625e5959))

### 📚 Documentation

* Generate AGENTS.md with codex ([42efd28](https://github.com/inference-gateway/rust-adk/commit/42efd281bd28e46168129a05d3f4f8e1beb65e8d))
* Regenerate CLAUDE.md ([9e6dcb3](https://github.com/inference-gateway/rust-adk/commit/9e6dcb35800bacd673aa46f59535e60256a4c808))

### 🔧 Miscellaneous

* **deps:** Add codex and bump infer CLI ([58beffc](https://github.com/inference-gateway/rust-adk/commit/58beffc689cf4af7ae48d1f8b68afdf390559d45))
* **deps:** bump claude-code 2.1.148 -> 2.1.158 ([#57](https://github.com/inference-gateway/rust-adk/issues/57)) ([927f57c](https://github.com/inference-gateway/rust-adk/commit/927f57c62f6ad0b1d01595c9063d68902f950053))
* **deps:** bump claude-code 2.1.158 -> 2.1.161, claude-code-action v1.0.133 -> v1.0.135 ([#65](https://github.com/inference-gateway/rust-adk/issues/65)) ([7c8fad3](https://github.com/inference-gateway/rust-adk/commit/7c8fad3e54b37569ff1a95a0c2509c0059564b1c))
* **deps:** bump claude-code 2.1.161 -> 2.1.170, claude-code-action v1.0.135 -> v1.0.142 ([#70](https://github.com/inference-gateway/rust-adk/issues/70)) ([82161f1](https://github.com/inference-gateway/rust-adk/commit/82161f15c800f7a2ae8400cc3ed58d8246c0b47c))
* **deps:** bump claude-code 2.1.170 -> 2.1.177, claude-code-action v1.0.142 -> v1.0.150 ([#72](https://github.com/inference-gateway/rust-adk/issues/72)) ([8e38e7c](https://github.com/inference-gateway/rust-adk/commit/8e38e7c5392c1f00622ad1351a741fd99e1b1461))
* **deps:** bump codex 0.133.0 -> 0.135.0 ([#61](https://github.com/inference-gateway/rust-adk/issues/61)) ([33f3996](https://github.com/inference-gateway/rust-adk/commit/33f399680b5277dccaf225a316336c86fa336f7f))
* **deps:** Bump dev dependencies ([e91c98d](https://github.com/inference-gateway/rust-adk/commit/e91c98de7f6f6c2c834d118a7dcd15db2d8c7259))
* **deps:** bump infer CLI v0.117.0 -> v0.117.1, infer-action v0.9.1 -> v0.11.1 ([#56](https://github.com/inference-gateway/rust-adk/issues/56)) ([57f79a7](https://github.com/inference-gateway/rust-adk/commit/57f79a77b6203cc37a448bbb0701ea67ae526167))
* **deps:** bump infer CLI v0.117.1 -> v0.119.0, infer-action v0.11.2 -> v0.11.4 ([#62](https://github.com/inference-gateway/rust-adk/issues/62)) ([faaf51d](https://github.com/inference-gateway/rust-adk/commit/faaf51d6769be495fc22abc36a2eefa8e1351435))
* **deps:** bump infer CLI v0.119.0 -> v0.120.0, infer-action v0.11.4 -> v0.11.6 ([#63](https://github.com/inference-gateway/rust-adk/issues/63)) ([b42ef94](https://github.com/inference-gateway/rust-adk/commit/b42ef949603a408980157a502faa52833333e799))
* **deps:** bump infer CLI v0.120.0 -> v0.120.1, infer-action v0.11.6 -> v0.11.7 ([#64](https://github.com/inference-gateway/rust-adk/issues/64)) ([3bc28ab](https://github.com/inference-gateway/rust-adk/commit/3bc28abbf82c2980c823e3cc87fe37de1ca05218))
* **deps:** bump infer CLI v0.120.1 -> v0.121.0 ([#66](https://github.com/inference-gateway/rust-adk/issues/66)) ([4fa71af](https://github.com/inference-gateway/rust-adk/commit/4fa71af7600b945f31cbbc462823cc56dc8dfab7))
* **deps:** bump infer CLI v0.121.0 -> v0.121.1, infer-action v0.12.1 -> v0.13.1 ([#71](https://github.com/inference-gateway/rust-adk/issues/71)) ([6058f98](https://github.com/inference-gateway/rust-adk/commit/6058f980cc73857b0dd831b14ded9cb9a815cded))
* **deps:** bump infer-action v0.11.1 -> v0.11.2 ([#60](https://github.com/inference-gateway/rust-adk/issues/60)) ([8e6ae99](https://github.com/inference-gateway/rust-adk/commit/8e6ae999fd8c5c0d5de01da72cef30d559b68553))
* **deps:** bump infer-action v0.11.7 -> v0.12.1 ([#67](https://github.com/inference-gateway/rust-adk/issues/67)) ([ca41699](https://github.com/inference-gateway/rust-adk/commit/ca41699df23abb0b741b2025170b5b62a9878bbb))
* **deps:** Bump inference-gateway/.github/.github/workflows/claude.yml ([#47](https://github.com/inference-gateway/rust-adk/issues/47)) ([5f6af83](https://github.com/inference-gateway/rust-adk/commit/5f6af8367f0d323425ef434ff65d618a5e799e90))
* **deps:** bump the cargo group with 2 updates ([#69](https://github.com/inference-gateway/rust-adk/issues/69)) ([2d8b1a2](https://github.com/inference-gateway/rust-adk/commit/2d8b1a200441455361e7ec122a665167a2f3153e))
* **deps:** bump the cargo group with 2 updates ([#74](https://github.com/inference-gateway/rust-adk/issues/74)) ([0619744](https://github.com/inference-gateway/rust-adk/commit/0619744d2f7a3c8f3f8b092979055d6204d09476))
* **deps:** bump the cargo group with 3 updates ([#48](https://github.com/inference-gateway/rust-adk/issues/48)) ([c6247a8](https://github.com/inference-gateway/rust-adk/commit/c6247a865c8af3aa0a8e709827475e80d3d117d2))
* **deps:** Bump the cargo-minor-and-patch group with 3 updates ([#45](https://github.com/inference-gateway/rust-adk/issues/45)) ([118ffb9](https://github.com/inference-gateway/rust-adk/commit/118ffb98e1b6ef18e922f1a0460601632bf6df1a))
* **deps:** bump the github-actions group with 2 updates ([#59](https://github.com/inference-gateway/rust-adk/issues/59)) ([8a215b0](https://github.com/inference-gateway/rust-adk/commit/8a215b05731f2f5928c78766d09fd5f0e44b0814))
* **deps:** bump the github-actions group with 2 updates ([#73](https://github.com/inference-gateway/rust-adk/issues/73)) ([9ea8c59](https://github.com/inference-gateway/rust-adk/commit/9ea8c59295a981e0b754b1a886915f396ce6bdf2))
* **deps:** Update claude-code version to 2.1.141 and infer.flake to v0.109.11 ([a296491](https://github.com/inference-gateway/rust-adk/commit/a296491dc4cf1a9fb4c367d737b0538c294f85e5))
* **deps:** update schema version from 1.12.0 to 1.13.0 in manifest.toml ([86cb6ec](https://github.com/inference-gateway/rust-adk/commit/86cb6ec5c99d3fddf2e8cb2213cf4672a7fbaba5))
* **docs:** Generate AGENTS.md file ([c09beb0](https://github.com/inference-gateway/rust-adk/commit/c09beb064ba0852728a14a1917e3e4db1e399f32))
* **docs:** Generate CLAUDE.md file ([d8e68c2](https://github.com/inference-gateway/rust-adk/commit/d8e68c2bd62a6994bc284898e29df4e29102fceb))
* **docs:** Remove AGENTS.md and CLAUDE.md ([984a603](https://github.com/inference-gateway/rust-adk/commit/984a603c106a3fad52b528709974cda74682c101))
* **flox:** add missing manifest.lock file ([e4c4d05](https://github.com/inference-gateway/rust-adk/commit/e4c4d051b6698105102b93ace712d0c77f039342))
* **flox:** Bump schema version ([483b53c](https://github.com/inference-gateway/rust-adk/commit/483b53ce058c077f369dc178b960f02d75874141))
* **license:** Update license to Apache 2.0 ([adfac0a](https://github.com/inference-gateway/rust-adk/commit/adfac0afcaa24e250e81ec292d2d6669c1f39777))
* Regenerate infer CLI configurations ([9fb2962](https://github.com/inference-gateway/rust-adk/commit/9fb29624d5255f029155f3523f3e6cdf8312a223))
* Replace em dahses with regular dashes ([602fc14](https://github.com/inference-gateway/rust-adk/commit/602fc146aa51735a28f97c589891d8d868ce82a5))
* Small fix nit-picking ([a065ef2](https://github.com/inference-gateway/rust-adk/commit/a065ef289ccf109c6487b203b39d4d5500fe38d0))

## [0.4.3](https://github.com/inference-gateway/rust-adk/compare/0.4.2...0.4.3) (2026-05-18)

### ♻️ Improvements

* **docs:** Some cleanups - replace emdashes and remove overwehlming docs ([a1915e9](https://github.com/inference-gateway/rust-adk/commit/a1915e90480bdbcd99dedb219c1cc2dd8f97cc82))

## [0.4.2](https://github.com/inference-gateway/rust-adk/compare/0.4.1...0.4.2) (2026-05-18)

### ♻️ Improvements

* **docs:** Re-word production-ready with enterprise-ready ([8df2150](https://github.com/inference-gateway/rust-adk/commit/8df21505d2b02a583c931c87a81fcb22eac7203c))

### 📚 Documentation

* **readme:** Cleanup - remove table of content entry ([6117976](https://github.com/inference-gateway/rust-adk/commit/6117976c3c0ec3147561b16827fa418f9e05fb13))

## [0.4.1](https://github.com/inference-gateway/rust-adk/compare/0.4.0...0.4.1) (2026-05-18)

### ♻️ Improvements

* Load Config via envy, drop env reads from the library ([#42](https://github.com/inference-gateway/rust-adk/issues/42)) ([43b2b84](https://github.com/inference-gateway/rust-adk/commit/43b2b8479c0c0166f5d4bde8a56dbc02d67a54c2))

### 🐛 Bug Fixes

* **dependabot:** Drop duplicated deps scope from commit prefix ([50f37fb](https://github.com/inference-gateway/rust-adk/commit/50f37fb32c6365808d0a8d2b6073f29d0e7e3720))
* **dependabot:** Remove versioning-strategy ([d8cb4a1](https://github.com/inference-gateway/rust-adk/commit/d8cb4a1b300afd7559b6113d2e602933ce1b4284))

### 👷 CI

* **deps:** Bump anthropics/claude-code-action in the actions-all group ([#43](https://github.com/inference-gateway/rust-adk/issues/43)) ([e73be5e](https://github.com/inference-gateway/rust-adk/commit/e73be5ecaf1ac4950a4235cc54093098ca7b9cc5))
* **deps:** bump the actions-all group across 1 directory with 2 updates ([#35](https://github.com/inference-gateway/rust-adk/issues/35)) ([e13d384](https://github.com/inference-gateway/rust-adk/commit/e13d384ee8df9945573bb479fb209bafd1c64e48))

### 📚 Documentation

* **readme:** Update stale code snippets and env-var docs ([07a042c](https://github.com/inference-gateway/rust-adk/commit/07a042cf428bf7ed32070c324c9feee5fd7d13e2))

### 🔧 Miscellaneous

* Add dependabot config ([ceeaee2](https://github.com/inference-gateway/rust-adk/commit/ceeaee2a95f2d32b1297bf27b1ebd7322a6bbe58))
* Add infer CLI for development ([#41](https://github.com/inference-gateway/rust-adk/issues/41)) ([5bc8d9a](https://github.com/inference-gateway/rust-adk/commit/5bc8d9a54907ee8be1c8e558bdd376c6fef0f34d))
* **deps:** Bump axum-server from 0.7.3 to 0.8.0 ([#39](https://github.com/inference-gateway/rust-adk/issues/39)) ([7487b03](https://github.com/inference-gateway/rust-adk/commit/7487b03340b1e066f7a036deb9166800b5b5f205))
* **deps:** Bump rcgen from 0.13.2 to 0.14.8 ([#40](https://github.com/inference-gateway/rust-adk/issues/40)) ([7ec84a3](https://github.com/inference-gateway/rust-adk/commit/7ec84a369878c19e83b5ce4c9ecad39f3fbd361c))
* **deps:** Bump redis from 0.27.6 to 1.2.1 ([#38](https://github.com/inference-gateway/rust-adk/issues/38)) ([16f37b7](https://github.com/inference-gateway/rust-adk/commit/16f37b7275708cc6460857f863c2841cbdb24338))
* **deps:** bump the cargo-minor-and-patch group across 1 directory with 3 updates ([#36](https://github.com/inference-gateway/rust-adk/issues/36)) ([efc2bc9](https://github.com/inference-gateway/rust-adk/commit/efc2bc96689cc6e328ebd97d36ebda84e29fc19c))
* **deps:** Bump x509-parser from 0.16.0 to 0.18.1 ([#37](https://github.com/inference-gateway/rust-adk/issues/37)) ([deca3e2](https://github.com/inference-gateway/rust-adk/commit/deca3e2fa59d19c0f0d481511970c81265ee6ebc))

## [0.4.0](https://github.com/inference-gateway/rust-adk/compare/0.3.1...0.4.0) (2026-05-12)

### ✨ Features

* **protocol:** Implement tasks/resubscribe and agent/getAuthenticatedExtendedCard ([#24](https://github.com/inference-gateway/rust-adk/issues/24)) ([cf36ad1](https://github.com/inference-gateway/rust-adk/commit/cf36ad1fd9a2f4113d5493dc976820f79d852d4d)), closes [#22](https://github.com/inference-gateway/rust-adk/issues/22)
* **server:** Enforce authentication on agent/getAuthenticatedExtendedCard and wire up AuthConfig ([#27](https://github.com/inference-gateway/rust-adk/issues/27)) ([5efa830](https://github.com/inference-gateway/rust-adk/commit/5efa830d8d097346790caa2b1f20cf6bf938e80d)), closes [#25](https://github.com/inference-gateway/rust-adk/issues/25)
* **server:** Wire up TlsConfig for TLS termination and mTLS client certs ([#32](https://github.com/inference-gateway/rust-adk/issues/32)) ([44652b5](https://github.com/inference-gateway/rust-adk/commit/44652b57403ab7b8362e4f4cf01a32b0fe180d0f))

### 📚 Documentation

* **examples:** Add tasks/resubscribe and agent/getAuthenticatedExtendedCard examples ([#26](https://github.com/inference-gateway/rust-adk/issues/26)) ([9d4714c](https://github.com/inference-gateway/rust-adk/commit/9d4714c2654a0c1f941cda774d9390a0a571a0b0)), closes [#23](https://github.com/inference-gateway/rust-adk/issues/23)

## [0.3.1](https://github.com/inference-gateway/rust-adk/compare/0.3.0...0.3.1) (2026-05-12)

### ♻️ Improvements

* **server:** Drop hardcoded sdk_version from health response ([2481af3](https://github.com/inference-gateway/rust-adk/commit/2481af3384fcac1fd5ac06e37b575339c5cfbbcb))

### 🐛 Bug Fixes

* **docs:** Remove emojis to fix links on crates.io ([9ca3508](https://github.com/inference-gateway/rust-adk/commit/9ca350838a8465d3cd134529bcfb21473c6bbb3d))

### 📚 Documentation

* Use better wording instead of just Docker support call it OCI compliant ([e3ed821](https://github.com/inference-gateway/rust-adk/commit/e3ed8212d90439acab46f0afe017674e85f7cba6))

## [0.3.0](https://github.com/inference-gateway/rust-adk/compare/0.2.5...0.3.0) (2026-05-12)

### ✨ Features

* **server:** Implement A2A JSON-RPC method dispatch ([#20](https://github.com/inference-gateway/rust-adk/issues/20)) ([67c5fcf](https://github.com/inference-gateway/rust-adk/commit/67c5fcf76d3d0eb3102b5cfeeee07424626f11af))
* Streaming, queue + Redis storage, and per-method A2A examples ([#21](https://github.com/inference-gateway/rust-adk/issues/21)) ([9b94bbe](https://github.com/inference-gateway/rust-adk/commit/9b94bbeaa660567cff3da6ecfc791eb058deab3d)), closes [#15](https://github.com/inference-gateway/rust-adk/issues/15)

### 👷 CI

* Bump the version of actions/create-github-app-token ([32c9f49](https://github.com/inference-gateway/rust-adk/commit/32c9f492ee7fa5f3f56084793a80585b6ddc4434))

## [0.2.5](https://github.com/inference-gateway/rust-adk/compare/0.2.4...0.2.5) (2026-05-11)

### 👷 CI

* Use crates.io trusted publishing via OIDC ([0a01d6e](https://github.com/inference-gateway/rust-adk/commit/0a01d6eaa2f0aa9499bc6e08567e71d3578fc20f))

## [0.2.4](https://github.com/inference-gateway/rust-adk/compare/0.2.3...0.2.4) (2026-05-11)

### ♻️ Improvements

* Regenerate A2A types from canonical schema ([#18](https://github.com/inference-gateway/rust-adk/issues/18)) ([dd9b569](https://github.com/inference-gateway/rust-adk/commit/dd9b5690f9e64c16b2f459e77ae6426213bfd3d1)), closes [#14](https://github.com/inference-gateway/rust-adk/issues/14)
* Remove outdated copilot-instructions.md file ([89afde5](https://github.com/inference-gateway/rust-adk/commit/89afde521301eed48a66aa92ac73a464d0ce82c0))
* Restructure examples into self-contained server/client scenarios ([#19](https://github.com/inference-gateway/rust-adk/issues/19)) ([95149e6](https://github.com/inference-gateway/rust-adk/commit/95149e654dd71f51dcf30dff198e7818d2e78883)), closes [#18](https://github.com/inference-gateway/rust-adk/issues/18)

### 👷 CI

* Bump actions to their latest ([5111cd0](https://github.com/inference-gateway/rust-adk/commit/5111cd04b85a463b37dd3e61bed9d7ba30f8873d))
* Enable display report for Claude Code action ([6b2e22d](https://github.com/inference-gateway/rust-adk/commit/6b2e22d4ae008b55033b23e9203230e52f6d4e5b))

### 🔧 Miscellaneous

* Remove outdated issue templates for bug reports, feature requests, and refactor requests ([f37489f](https://github.com/inference-gateway/rust-adk/commit/f37489f1cb4992a3a1ce5988ac3f03bcced4308e))
* Upgrade inference-gateway-sdk to 0.13.3 and switch to Flox ([73183e2](https://github.com/inference-gateway/rust-adk/commit/73183e24475df297f565786b3d4808f3a4de6165))

## [0.2.3](https://github.com/inference-gateway/rust-adk/compare/0.2.2...0.2.3) (2026-05-07)

### ♻️ Improvements

* Improve clippy linting by adding collapsible_if allows in config and server files ([a577f43](https://github.com/inference-gateway/rust-adk/commit/a577f439c4b57cd1c7808e40886577a25183d92d))

### 🐛 Bug Fixes

* **ci:** Fix linting errors in test files ([#11](https://github.com/inference-gateway/rust-adk/issues/11)) ([1098987](https://github.com/inference-gateway/rust-adk/commit/109898716feae3607cdc686a0948600436fd2e7f))

### 👷 CI

* Remove claude-code review ([7cecb94](https://github.com/inference-gateway/rust-adk/commit/7cecb941e29d27bf49ea3c5c5584392e2db518ad))
* Update system prompt and allowed tools in Claude workflow ([5cdc50f](https://github.com/inference-gateway/rust-adk/commit/5cdc50f2d288aae012538b33579f0b8a04e5f0c8))

### 🔧 Miscellaneous

* Add issue templates for bug reports, feature requests, and refactor requests ([fb229dd](https://github.com/inference-gateway/rust-adk/commit/fb229dd89423657586386989fb24ce114107b21f))
* Run formatting ([9ce0fb0](https://github.com/inference-gateway/rust-adk/commit/9ce0fb09a28f3eb064a1ef1874c6727a14a96f88))

## [0.2.2](https://github.com/inference-gateway/rust-adk/compare/0.2.1...0.2.2) (2025-07-30)

### 👷 CI

* **workflow:** Update actions/checkout version to v4.2.2 ([16c4a78](https://github.com/inference-gateway/rust-adk/commit/16c4a7888714b5ca7490df56d932a22fb7a372c2))

### 📚 Documentation

* Add contributing guidelines for Rust ADK ([6ca000f](https://github.com/inference-gateway/rust-adk/commit/6ca000fcfca192d15e627ba5f6523597096b3ff9))

## [0.2.1](https://github.com/inference-gateway/rust-adk/compare/0.2.0...0.2.1) (2025-07-30)

### 👷 CI

* **release:** Update GitHub Actions workflow for improved token handling and configuration ([c69747a](https://github.com/inference-gateway/rust-adk/commit/c69747ab2ba3afe4effca48388ac46f06a53e883))

## [0.2.0](https://github.com/inference-gateway/rust-adk/compare/0.1.3...0.2.0) (2025-07-30)

### ✨ Features

* **server:** Add AgentCardOverrides for customizable agent card fields ([6382964](https://github.com/inference-gateway/rust-adk/commit/6382964e721ba240db48fd8b04f54b9fa059e4cb))

### 🐛 Bug Fixes

* **server:** Update agent card loading to accept optional parameters ([4fb5354](https://github.com/inference-gateway/rust-adk/commit/4fb53549e2ded1cc92beabb990d0f7de6e98d7e3))

### ✅ Miscellaneous

* **a2a_server:** Add  validation suite for A2A server functionality ([d9aafbb](https://github.com/inference-gateway/rust-adk/commit/d9aafbb64d723f16e55c8dfd624f08656676ecd9))

## [0.1.3](https://github.com/inference-gateway/rust-adk/compare/0.1.2...0.1.3) (2025-07-30)

### ♻️ Improvements

* **package:** Remove redundant keyword from Cargo.toml ([d38394f](https://github.com/inference-gateway/rust-adk/commit/d38394f7be5aaf2e302881f537edb5fc113e76ed))

## [0.1.2](https://github.com/inference-gateway/rust-adk/compare/0.1.1...0.1.2) (2025-07-30)

### ♻️ Improvements

* **package:** Add metadata fields to Cargo.toml ([d4bbfca](https://github.com/inference-gateway/rust-adk/commit/d4bbfca48ede6bb1f12ebc87970c4a7afdbe3773))

## [0.1.1](https://github.com/inference-gateway/rust-adk/compare/0.1.0...0.1.1) (2025-07-30)

### ♻️ Improvements

* **examples:** Add A2A server example with toolbox functionality ([791a01b](https://github.com/inference-gateway/rust-adk/commit/791a01b85c458e3c399bda9547aa014940c0db18))
