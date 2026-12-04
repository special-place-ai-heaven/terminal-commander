# Changelog

## [0.5.7](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.5.6...v0.5.7) (2026-12-04)


### Features

* **subscription:** opt in to wake pulls on job exit ([636182e](https://github.com/special-place-ai-heaven/terminal-commander/commit/636182e30ee2b5fb64519c6607bb2268ef53b9c1))


### Bug Fixes

* **mcp:** guard owner-page abandon by elicitation ID ([82ff25d](https://github.com/special-place-ai-heaven/terminal-commander/commit/82ff25d6dd4a779e8bec68564d276c9b9802cd06))

## [0.5.6](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.5.5...v0.5.6) (2026-12-04)


### Bug Fixes

* collect late watch signals after terminal status ([7b3dc6d](https://github.com/special-place-ai-heaven/terminal-commander/commit/7b3dc6d6b6bf2aec406fce199dd9f1d3ae4c7ecf))
* preserve repeat counts in watch results ([7b3dc6d](https://github.com/special-place-ai-heaven/terminal-commander/commit/7b3dc6d6b6bf2aec406fce199dd9f1d3ae4c7ecf))
* report a job exit observed after the final watch drain ([7b3dc6d](https://github.com/special-place-ai-heaven/terminal-commander/commit/7b3dc6d6b6bf2aec406fce199dd9f1d3ae4c7ecf))

## [0.5.5](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.5.4...v0.5.5) (2026-12-03)


### Features

* **cli:** Add socket-free embedded execution for Code Mode CLI ([#314](https://github.com/special-place-ai-heaven/terminal-commander/issues/314)) ([03a3901](https://github.com/special-place-ai-heaven/terminal-commander/commit/03a3901918e9e4f3ec4a53855f15dfb7cdeff4e8))

## [0.5.4](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.5.3...v0.5.4) (2026-12-03)


### Bug Fixes

* **codemode:** make waiting for any job discoverable ([4027d3d](https://github.com/special-place-ai-heaven/terminal-commander/commit/4027d3d9b36fde402f47d2c93d68ccbc94135769))

## [0.5.3](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.5.2...v0.5.3) (2026-12-02)


### Bug Fixes

* **deps:** refresh stable Rust dependencies ([78a3ac9](https://github.com/special-place-ai-heaven/terminal-commander/commit/78a3ac96017d6fb8c1b45c258aedc1c4ad604f44))

## [0.5.2](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.5.1...v0.5.2) (2026-12-02)


### Features

* **agents:** publish native steering across TC surfaces ([5a30aab](https://github.com/special-place-ai-heaven/terminal-commander/commit/5a30aab70be0946c1996ef48c748e386c1a8053d))
* **agents:** ship native steering and Code Mode onboarding ([7abd769](https://github.com/special-place-ai-heaven/terminal-commander/commit/7abd769f7a4b65b4df539cb6a59cb2c14d6361b4))
* **agents:** steer native tools and Terminal Commander ([fa95bc8](https://github.com/special-place-ai-heaven/terminal-commander/commit/fa95bc8a6c665367e5d1f4779559b8d2bcc741d5))
* **cli:** offer Code Mode by default during interactive setup ([463c5fb](https://github.com/special-place-ai-heaven/terminal-commander/commit/463c5fb0c239a5424ce403602086e34c152e9a1b))

## [0.5.1](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.5.0...v0.5.1) (2026-11-24)


### Features

* **cli:** accept --surface mcp-full and mcp-compact ([783e111](https://github.com/special-place-ai-heaven/terminal-commander/commit/783e111e4749d4c1380b111844d5149caeb50176))


### Bug Fixes

* **update:** choose the tool surface, report the version, update big Claude configs ([724cd4a](https://github.com/special-place-ai-heaven/terminal-commander/commit/724cd4a570cfe8cdc1bac3fcf6e44cf535c94f29))
* **update:** choose the tool surface, report the version, update big Claude configs ([d8a5863](https://github.com/special-place-ai-heaven/terminal-commander/commit/d8a58630837090c20677e9eba6f912b2f67d18c6))

## [0.5.0](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.4.0...v0.5.0) (2026-11-23)


### ⚠ BREAKING CHANGES

* **surface:** clients that relied on the granular tools without setting TC_SURFACE must now set TC_SURFACE=full.

### Features

* **surface:** make code mode the default MCP surface ([5f5ab99](https://github.com/special-place-ai-heaven/terminal-commander/commit/5f5ab99bd192de846c36022b88dc9e38d384edfa))

## [0.4.0](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.19...v0.4.0) (2026-11-23)


### Features

* **codemode:** add Pure-Rust Code Mode sandbox, TC_SURFACE=code, and CLI code/q ([#300](https://github.com/special-place-ai-heaven/terminal-commander/issues/300)) ([894176b](https://github.com/special-place-ai-heaven/terminal-commander/commit/894176bce24199e7e978b071a6d4df1b7327b7e1))

## [0.3.19](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.18...v0.3.19) (2026-11-11)


### Features

* **bucket_wait:** caller-chosen wait up to a policy ceiling, wake on match, return on exit ([#285](https://github.com/special-place-ai-heaven/terminal-commander/issues/285)) ([8a85e2b](https://github.com/special-place-ai-heaven/terminal-commander/commit/8a85e2bdd782b79ea6f6dce8b6b68f112fb9b136))

## [0.3.18](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.17...v0.3.18) (2026-11-11)


### Bug Fixes

* **deps:** bump rmcp and rusqlite for RUSTSEC advisories ([#288](https://github.com/special-place-ai-heaven/terminal-commander/issues/288)) ([81f0981](https://github.com/special-place-ai-heaven/terminal-commander/commit/81f098102c28fc6d17c8d33eb09bbe1cb167ec96))

## [0.3.17](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.16...v0.3.17) (2026-11-05)


### Bug Fixes

* **npm:** warn when update ran from a stale launcher copy ([#280](https://github.com/special-place-ai-heaven/terminal-commander/issues/280)) ([6276b1a](https://github.com/special-place-ai-heaven/terminal-commander/commit/6276b1ae6cca3ce6d51ab4f9f9d4f6e30866c280))

## [0.3.16](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.15...v0.3.16) (2026-11-04)


### Bug Fixes

* **probes:** give the cleanup proof budgets a loaded host can meet ([#275](https://github.com/special-place-ai-heaven/terminal-commander/issues/275)) ([56ef404](https://github.com/special-place-ai-heaven/terminal-commander/commit/56ef404953b6cec78921c34e53620c8a3a3e95aa))

## [0.3.15](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.14...v0.3.15) (2026-10-10)


### Features

* **embed:** bring full engine parity and harden process supervision ([dfd0e6f](https://github.com/special-place-ai-heaven/terminal-commander/commit/dfd0e6fa6ea8aaecaa2a52a7488eb71ded9a76fc))


### Bug Fixes

* **probes:** retry timed-out cleanup observations within proof budget ([dfd0e6f](https://github.com/special-place-ai-heaven/terminal-commander/commit/dfd0e6fa6ea8aaecaa2a52a7488eb71ded9a76fc))
* **probes:** retry transient grace-proof timeouts ([f2b9f20](https://github.com/special-place-ai-heaven/terminal-commander/commit/f2b9f201e3a37f03e63db714cfc5b1d9f901946c))
* **probes:** tolerate departing non-anchor processes during cleanup proof ([d7cebfe](https://github.com/special-place-ai-heaven/terminal-commander/commit/d7cebfebf26d2667b3c0cb2aadc0f1f49c2d6a8d))

## [0.3.14](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.13...v0.3.14) (2026-10-06)


### Features

* **daemon:** exit_reason host_ceiling with audit row ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **daemon:** governor policy, limits on every start lane, ceiling receipts ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **daemon:** host ceiling, governor in start and running status, honest rlimit rule ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **mcp:** limits on the five start tools; governor in status and policy ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **probes:** expose governor::available_mode for policy_status ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **probes:** host ceiling, final mode at spawn, cgroup cleanup, honest modes ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **probes:** kernel limit messages decide ceiling hits; rlimit only from boot ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **probes:** kernel-enforced per-job memory and priority limits ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **probes:** report host_ceiling_hit with a bounded inference ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* resource governor - kernel-enforced per-job and host memory ceilings ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))


### Bug Fixes

* **daemon:** deterministic PTY governor report; Linux governor tests both modes ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **daemon:** host-ceiling test owns its process; failed host join is surfaced ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **daemon:** stopped governed jobs keep governor mode and peak ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **governor:** host uninstall retries EBUSY off-worker; tests release the ceiling ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **governor:** release the host ceiling on clean daemon shutdown ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **probes:** host baseline before join, periodic port drain, isolated test ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))
* **probes:** per-daemon cgroup names so daemons do not share one ceiling ([4b0ea43](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b0ea432c708c0a30f514c2265a8f6aa264a9b4c))

## [0.3.13](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.12...v0.3.13) (2026-10-06)


### Features

* **cli:** print the running daemon's executable in status ([9ed42e5](https://github.com/special-place-ai-heaven/terminal-commander/commit/9ed42e52d95b1cb4de2536929f84b8522f145985))
* **daemon:** carry confirmed discovery answers to a new daemon ([9ed42e5](https://github.com/special-place-ai-heaven/terminal-commander/commit/9ed42e52d95b1cb4de2536929f84b8522f145985))
* **npm:** doctor daemon shows the running daemon exe and flags a non-stable copy ([47cd245](https://github.com/special-place-ai-heaven/terminal-commander/commit/47cd2453fe6a202d2c83baa8132ef66fafdba138))


### Bug Fixes

* 0.3.13 - discovery staleness, running-exe doctor, install-path CI, changelog dedupe ([da2e93d](https://github.com/special-place-ai-heaven/terminal-commander/commit/da2e93df1576764351d36b09133368ec702c0d76))
* **daemon:** report a timed-out probe with its last confirmed answers ([9ed42e5](https://github.com/special-place-ai-heaven/terminal-commander/commit/9ed42e52d95b1cb4de2536929f84b8522f145985))
* **mcp:** name only full-surface tools in run_and_watch recover hints ([9ed42e5](https://github.com/special-place-ai-heaven/terminal-commander/commit/9ed42e52d95b1cb4de2536929f84b8522f145985))
* **release:** stop listing root-package commits twice in the changelog ([9ed42e5](https://github.com/special-place-ai-heaven/terminal-commander/commit/9ed42e52d95b1cb4de2536929f84b8522f145985))

## [0.3.12](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.11...v0.3.12) (2026-10-06)


### Features

* **mcp:** system_discover takes a `detail` level and returns a summary by default ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **registry:** evaluate a rule's own examples in registry_test, registry_upsert and pack import ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))


### Bug Fixes

* 0.3.12 - autostart, daemon isolation, WSLENV, owner-only endpoint, honest config and status ([91a01f0](https://github.com/special-place-ai-heaven/terminal-commander/commit/91a01f0cbdf0aa874543d4b241cda9be2ff3561c))
* **core,sifters,store:** carry the registry rule id on signal events ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **core:** deserialize {"match": false} rule example expectations as NoMatch ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon,ipc:** make the daemon endpoint, store and logs owner-only ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon,npm:** give every daemon child the child environment and start over a stale socket ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon,npm:** give every daemon child the child environment and start over a stale socket ([2331a66](https://github.com/special-place-ai-heaven/terminal-commander/commit/2331a66f9260e5170d0d89aad55766a695773303))
* **daemon,npm:** keep the autostarted daemon alive when its terminal closes ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon,npm:** keep the autostarted daemon alive when its terminal closes ([07e8aad](https://github.com/special-place-ai-heaven/terminal-commander/commit/07e8aad95a8ac16ccc1453e7ce62cf0c528f6ca9))
* **daemon,supervisor:** filter WSLENV for every spawn and for the daemon itself ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon,supervisor:** filter WSLENV for every spawn and for the daemon itself ([02ef1f9](https://github.com/special-place-ai-heaven/terminal-commander/commit/02ef1f9d0df5c221f0498f8c4df941dd31633c0b))
* **daemon:** fall back when an accepted credential link is never opened ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon:** keep secret-shaped WSLENV entries out of model-issued WSL launches ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon:** keep secret-shaped WSLENV entries out of model-issued WSL launches ([3bf0476](https://github.com/special-place-ai-heaven/terminal-commander/commit/3bf04767bc07df83a03653818ea136e70181acd9))
* **daemon:** let the browser close the credential page connection first ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon:** never accept a config key that does nothing ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon:** never export a masked snapshot value into a live shell ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon:** report a status served from this boot's receipt as observed ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon:** serve an expired host-discovery result at once and refresh it in the background ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **daemon:** stop a child login shell from starting a second daemon on this daemon's socket ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **ipc,daemon:** name both identities when refusing another user ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **mcp:** fall back when the client does not take the credential elicitation ([032d325](https://github.com/special-place-ai-heaven/terminal-commander/commit/032d325e9055544130edc4fbcb92d0d7b5b7eaec))
* **npm:** doctor daemon diagnoses the native daemon on Windows ([00f2d6e](https://github.com/special-place-ai-heaven/terminal-commander/commit/00f2d6e92b9501e0067c8e70ab81d7667e822bc9))
* **npm:** doctor no longer reports a stale socket file as a running daemon ([f30ff4b](https://github.com/special-place-ai-heaven/terminal-commander/commit/f30ff4be094c877116a25e8c15d19f4662a926a2))
* **npm:** keep the autostart launcher alive through an immediate terminal hangup ([8fb8107](https://github.com/special-place-ai-heaven/terminal-commander/commit/8fb81072ef5bd07423db4d3708c43a0bc6b64544))
* **npm:** never autostart a second daemon inside a Terminal Commander process tree ([9c2da2b](https://github.com/special-place-ai-heaven/terminal-commander/commit/9c2da2b4f95599fd46c7d22b874fe4d4e91a6d10))
* **npm:** stop the Linux/WSL autostart from killing the user's shells ([463d815](https://github.com/special-place-ai-heaven/terminal-commander/commit/463d8154ceb69ee3f7fcd5caf7a26680bf53ed3d))

## [0.3.11](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.10...v0.3.11) (2026-10-05)


### Features

* **mcp,daemon:** optional receipt head, configurable tail, liveness on more lanes ([2b5e235](https://github.com/special-place-ai-heaven/terminal-commander/commit/2b5e235792cbd2e9efbe0c0a7e47429ada36cdd6))
* **mcp,daemon:** quiet-receipt coverage, running-job liveness, leaner tool surface ([2b5e235](https://github.com/special-place-ai-heaven/terminal-commander/commit/2b5e235792cbd2e9efbe0c0a7e47429ada36cdd6))
* responsive daemon, shapeable quiet receipt, job liveness, leaner tool surface ([c7a46dd](https://github.com/special-place-ai-heaven/terminal-commander/commit/c7a46dd0d80adc90bc6240daa5f13f1ef3aedb73))


### Bug Fixes

* **daemon,mcp:** reuse host discovery and check version skew via Health ([2b5e235](https://github.com/special-place-ai-heaven/terminal-commander/commit/2b5e235792cbd2e9efbe0c0a7e47429ada36cdd6))
* **daemon:** bound host discovery by one deadline ([2b5e235](https://github.com/special-place-ai-heaven/terminal-commander/commit/2b5e235792cbd2e9efbe0c0a7e47429ada36cdd6))
* **daemon:** run blocking IPC handlers off the async workers ([2b5e235](https://github.com/special-place-ai-heaven/terminal-commander/commit/2b5e235792cbd2e9efbe0c0a7e47429ada36cdd6))
* **daemon:** run system_discover off the async workers ([2b5e235](https://github.com/special-place-ai-heaven/terminal-commander/commit/2b5e235792cbd2e9efbe0c0a7e47429ada36cdd6))
* **mcp:** remove maintainer jargon from LLM-facing parameter descriptions ([2b5e235](https://github.com/special-place-ai-heaven/terminal-commander/commit/2b5e235792cbd2e9efbe0c0a7e47429ada36cdd6))
* **npm:** remove a stale CLI copy from the stable bin directory ([5257ba3](https://github.com/special-place-ai-heaven/terminal-commander/commit/5257ba399d91c6f72a6531d8f174509cc61858d2))

## [0.3.10](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.9...v0.3.10) (2026-10-01)


### Features

* **daemon:** raise argv per-item cap to 32768 bytes ([affaee2](https://github.com/special-place-ai-heaven/terminal-commander/commit/affaee298f2bd2abda87d2efa942c07339468dae))


### Bug Fixes

* **ci:** keep a green Windows verify from failing in post-hooks ([f68d6c1](https://github.com/special-place-ai-heaven/terminal-commander/commit/f68d6c10abd4014b55958e884beca08db8352575))
* **update:** recover Windows daemon stop without requiring Admin ([f8e4b61](https://github.com/special-place-ai-heaven/terminal-commander/commit/f8e4b61df0f948984d16dc8aa5c3c30c6414fbcd))
* **update:** recover Windows daemon stop without requiring Admin ([15cd8c5](https://github.com/special-place-ai-heaven/terminal-commander/commit/15cd8c53aa5bbf19d8db9606a11950e67e74c9fc))

## [0.3.9](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.8...v0.3.9) (2026-10-01)


### Bug Fixes

* **harness:** repair portable registration ([7d08451](https://github.com/special-place-ai-heaven/terminal-commander/commit/7d084516c6645acb90bb73cfa09f8b247b6d93e4))
* **tests:** keep TC47 runtime_state live-load probes alive until explicit stop ([f0680cc](https://github.com/special-place-ai-heaven/terminal-commander/commit/f0680cc93374572efbdf361c0dcfa1085a668943))

## [0.3.8](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.7...v0.3.8) (2026-10-01)


### Bug Fixes

* **mcp:** serve a client that reconnects without the initialize handshake ([90737e6](https://github.com/special-place-ai-heaven/terminal-commander/commit/90737e6d27b057945f9c394e7149605ffec12614))
* **mcp:** serve a client that reconnects without the initialize handshake ([90737e6](https://github.com/special-place-ai-heaven/terminal-commander/commit/90737e6d27b057945f9c394e7149605ffec12614))

## [0.3.7](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.6...v0.3.7) (2026-09-30)


### Bug Fixes

* **cli:** find the new launcher after `update` with any npm prefix ([9ed089d](https://github.com/special-place-ai-heaven/terminal-commander/commit/9ed089d0af755f3ff59eb94101a369594d9c8009))
* **cli:** use npm's own global root as the only launcher lookup ([c2b9fcd](https://github.com/special-place-ai-heaven/terminal-commander/commit/c2b9fcddd3a9f6d22c297ce1e2382ea64e508d31))
* **cli:** use npm's own global root to find the new launcher after update ([5d988a9](https://github.com/special-place-ai-heaven/terminal-commander/commit/5d988a91c74d37f4d20ecc6a462d5065083cc758))

## [0.3.6](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.5...v0.3.6) (2026-09-30)


### Bug Fixes

* **install:** stop running instances so an npm upgrade is never blocked ([b1add0c](https://github.com/special-place-ai-heaven/terminal-commander/commit/b1add0cf35d969d5851fcfce149f46fd33746fe0))
* **install:** stop running instances so an npm upgrade is never blocked ([790df3b](https://github.com/special-place-ai-heaven/terminal-commander/commit/790df3b9b5408a21fcc54ca2fe8568cfb0bf1657))

## [0.3.5](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.4...v0.3.5) (2026-09-30)


### Bug Fixes

* **install:** replace a duplicate Terminal Commander entry instead of adding one ([1989ef3](https://github.com/special-place-ai-heaven/terminal-commander/commit/1989ef35ef3cd6c331c61a7815ad2d23fcf4019f))
* **mcp:** succeed on the first call after the daemon goes away ([8a60735](https://github.com/special-place-ai-heaven/terminal-commander/commit/8a60735ce2aba3dbd6ba34d0ad6560b611821e52))
* recover the daemon on the first call, restart crashed daemons, no duplicate installer entries ([497ebb7](https://github.com/special-place-ai-heaven/terminal-commander/commit/497ebb789ff78dc003a3e2713afc9564327765e8))
* **supervisor:** let a crashed daemon be restarted on Linux and macOS ([8a60735](https://github.com/special-place-ai-heaven/terminal-commander/commit/8a60735ce2aba3dbd6ba34d0ad6560b611821e52))

## [0.3.4](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.3...v0.3.4) (2026-09-30)


### Bug Fixes

* **supervisor:** stop the daemon inheriting the adapter's stdio pipes ([7c27cad](https://github.com/special-place-ai-heaven/terminal-commander/commit/7c27cad4fead16f41792d9f366aa6bf865bdc640))

## [0.3.3](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.2...v0.3.3) (2026-09-30)


### Bug Fixes

* **release:** wait for the npm tarball before verify installs ([8ef042e](https://github.com/special-place-ai-heaven/terminal-commander/commit/8ef042eeea4fae92ae99d6d33cf71cf816d6b21b))

## [0.3.2](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.1...v0.3.2) (2026-09-29)


### Bug Fixes

* audit credential input and guard colon paths ([ab0f5d2](https://github.com/special-place-ai-heaven/terminal-commander/commit/ab0f5d250625a6b0e730519a99e322878510e7cc))
* restore harness onboarding and legacy MCP clients ([ab0f5d2](https://github.com/special-place-ai-heaven/terminal-commander/commit/ab0f5d250625a6b0e730519a99e322878510e7cc))
* restore harness onboarding and legacy MCP clients ([0ae4781](https://github.com/special-place-ai-heaven/terminal-commander/commit/0ae4781123e774eb17e703886a005c11d6b7cdfa))
* restore harness onboarding and legacy MCP clients ([f5cf925](https://github.com/special-place-ai-heaven/terminal-commander/commit/f5cf92528f6e593bf8d575486fcf8d774d4b4746))

## [0.3.1](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.3.0...v0.3.1) (2026-09-28)


### Features

* **daemon,mcp:** URL-mode elicitation as the first owner credential channel ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))
* **daemon,probes,cli:** ask the owner for PTY password prompts ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))
* **mcp:** credential_request tool and password-prompt teach ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))


### Bug Fixes

* **daemon,cli,ipc:** owner prompt names the program the daemon spawned ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))
* **daemon,ipc:** owner prompt names every request env key; honest wipe wording ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))
* **daemon,mcp:** unix clippy on the pinentry parse; live tool lists ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))
* **daemon:** an open owner prompt never holds up daemon shutdown; docs ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))
* **mcp,daemon:** answer `pending` while the owner holds the elicitation link ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))
* **probes:** keep the owner-secret echo mask armed across a repaint line ([2bca667](https://github.com/special-place-ai-heaven/terminal-commander/commit/2bca667cc3030f584815ff128283f6466b12d9f2))

## [0.3.0](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.2.1...v0.3.0) (2026-09-28)


### ⚠ BREAKING CHANGES

* **policy:** default to full_access so TC inherits the harness's trust
* **core,policy:** the one failsafe — TC never deletes OS-critical infrastructure

### Features

* **core,policy:** the one failsafe — TC never deletes OS-critical infrastructure ([6822281](https://github.com/special-place-ai-heaven/terminal-commander/commit/682228142649d8283613a442c50dfc2b6285e2b6))
* **core:** three-class protected set for the OS-removal failsafe ([6822281](https://github.com/special-place-ai-heaven/terminal-commander/commit/682228142649d8283613a442c50dfc2b6285e2b6))
* **mcp,daemon:** describe the full_access default and pin hardened denies explicitly ([6822281](https://github.com/special-place-ai-heaven/terminal-commander/commit/682228142649d8283613a442c50dfc2b6285e2b6))
* **policy:** default to full_access so TC inherits the harness's trust ([6822281](https://github.com/special-place-ai-heaven/terminal-commander/commit/682228142649d8283613a442c50dfc2b6285e2b6))


### Bug Fixes

* **core,daemon:** close os_guard parser gaps and guard shell_session_exec ([6822281](https://github.com/special-place-ai-heaven/terminal-commander/commit/682228142649d8283613a442c50dfc2b6285e2b6))
* **core:** cover device-mapper disks and launcher chdir in the failsafe ([6822281](https://github.com/special-place-ai-heaven/terminal-commander/commit/682228142649d8283613a442c50dfc2b6285e2b6))
* **core:** trim trailing dots and spaces from every Windows path segment ([6822281](https://github.com/special-place-ai-heaven/terminal-commander/commit/682228142649d8283613a442c50dfc2b6285e2b6))
* **daemon,mcp,ipc,docs:** honor explicit llm_can_activate_recipes, audit session os_guard denies, fix stale full_access wording ([6822281](https://github.com/special-place-ai-heaven/terminal-commander/commit/682228142649d8283613a442c50dfc2b6285e2b6))

## [0.2.1](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.2.0...v0.2.1) (2026-09-28)


### Bug Fixes

* **ci:** speak MCP 2026-07-28 in release presmoke and smoke drivers ([96c9dd5](https://github.com/special-place-ai-heaven/terminal-commander/commit/96c9dd531d5deb5578a36b00f2987d6589a1f7ec))

## [0.2.0](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.100...v0.2.0) (2026-09-28)


### ⚠ BREAKING CHANGES

* **policy:** allow_shell on by default; close FCR2 ledger findings 001-013
* **policy:** the developer_local profile now resolves allow_shell = true (shell_exec and interpreter argv run by default, combed and audited). It is withheld automatically when [policy.commands] allow_roots confines commands unless allow_shell = true is set explicitly. Operators who relied on the deny must set [policy.caps] allow_shell = false.

### Features

* **daemon,mcp:** flag shell pipelines whose exit is only the last stage's ([3253644](https://github.com/special-place-ai-heaven/terminal-commander/commit/32536442057f30f71a6c11aea8c0da5ccad5fbd4))
* **policy:** allow_shell on by default; close FCR2 ledger findings 001-013 ([3253644](https://github.com/special-place-ai-heaven/terminal-commander/commit/32536442057f30f71a6c11aea8c0da5ccad5fbd4))
* **policy:** allow_shell on by default; close FCR2 ledger findings 001-013 ([9806ea1](https://github.com/special-place-ai-heaven/terminal-commander/commit/9806ea185b4b8b995bbd3698aa0bb11c77aebbe3))


### Bug Fixes

* **core:** consume one word per o/O letter and match pwsh value flags by prefix ([3253644](https://github.com/special-place-ai-heaven/terminal-commander/commit/32536442057f30f71a6c11aea8c0da5ccad5fbd4))
* **core:** GNU env -S tokenizer and getopt wrapper options for the interpreter deny ([3253644](https://github.com/special-place-ai-heaven/terminal-commander/commit/32536442057f30f71a6c11aea8c0da5ccad5fbd4))
* **core:** read the interpreter option run getopt-style behind wrappers ([3253644](https://github.com/special-place-ai-heaven/terminal-commander/commit/32536442057f30f71a6c11aea8c0da5ccad5fbd4))
* **daemon:** name Linux paths on a Windows daemon instead of misresolving them ([3253644](https://github.com/special-place-ai-heaven/terminal-commander/commit/32536442057f30f71a6c11aea8c0da5ccad5fbd4))
* **mcp,ipc:** never re-send an idempotent read after a deadline timeout ([3253644](https://github.com/special-place-ai-heaven/terminal-commander/commit/32536442057f30f71a6c11aea8c0da5ccad5fbd4))
* **policy:** close FCR2-004 wrapper bypasses; recipes follow allow_shell; teach text reaches MCP ([3253644](https://github.com/special-place-ai-heaven/terminal-commander/commit/32536442057f30f71a6c11aea8c0da5ccad5fbd4))

## [0.1.100](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.99...v0.1.100) (2026-09-28)


### Bug Fixes

* **recipes:** harden shell deny, tombstone gate, and run audit ([5b0401d](https://github.com/special-place-ai-heaven/terminal-commander/commit/5b0401d29a472217133134b46de0b2ab26f69b88))

## [0.1.99](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.98...v0.1.99) (2026-09-28)


### ⚠ BREAKING CHANGES

* **recipes:** `from_mcp` on `recipe_activate`/`recipe_deactivate`/`recipe_import_seeds` now defaults to `true` (was `false`). A raw-IPC admin client other than the shipped CLI that omits `from_mcp` is no longer treated as admin; the shipped CLI already sends it explicitly, so `terminal-commander recipes ...` is unaffected.

### Bug Fixes

* **recipes:** close FCR-003, 004, 005, 010, 012–015 ([7990ccf](https://github.com/special-place-ai-heaven/terminal-commander/commit/7990ccf381ce82681685092e35acc195ed33b8e8))
* **recipes:** close remaining findings FCR-003..005 and FCR-010/012..015 ([7990ccf](https://github.com/special-place-ai-heaven/terminal-commander/commit/7990ccf381ce82681685092e35acc195ed33b8e8))
* **recipes:** keep admin IPC tests off the socket grant ([7990ccf](https://github.com/special-place-ai-heaven/terminal-commander/commit/7990ccf381ce82681685092e35acc195ed33b8e8))

## [0.1.98](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.97...v0.1.98) (2026-09-28)


### Bug Fixes

* **recipes:** close lifecycle findings FCR-002 and FCR-006..011 ([fc34211](https://github.com/special-place-ai-heaven/terminal-commander/commit/fc34211a184424d79ff9d3514d424910183acf12))

## [0.1.97](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.96...v0.1.97) (2026-09-28)


### Bug Fixes

* **core:** close FCR-001 shell-interpreter deny bypass ([094b165](https://github.com/special-place-ai-heaven/terminal-commander/commit/094b1650740c3e26f4e8eebb30e3c7e5c76a7613))

## [0.1.96](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.95...v0.1.96) (2026-09-27)


### Features

* **recipe:** import eight local argv seeds ([d7a3b15](https://github.com/special-place-ai-heaven/terminal-commander/commit/d7a3b1553e73f0d6e3fdab8d1c31b62364d2719b))
* **recipe:** import eight local argv seeds ([d7a3b15](https://github.com/special-place-ai-heaven/terminal-commander/commit/d7a3b1553e73f0d6e3fdab8d1c31b62364d2719b))

## [0.1.95](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.94...v0.1.95) (2026-09-27)


### Features

* **mcp:** steer shell denies to a matching recipe ([aed1117](https://github.com/special-place-ai-heaven/terminal-commander/commit/aed111723fc70c979c103250a14e84d5e81f00c7))

## [0.1.94](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.93...v0.1.94) (2026-09-27)


### Features

* **mcp:** recipe_* tools + compact recipe facade + recipe_run (GOAL 2) ([0948baf](https://github.com/special-place-ai-heaven/terminal-commander/commit/0948baffbf17d2e5525dc7fe652a4c41f7f5c428))
* **mcp:** recipe_* tools + compact recipe facade + recipe_run (GOAL 2) ([0948baf](https://github.com/special-place-ai-heaven/terminal-commander/commit/0948baffbf17d2e5525dc7fe652a4c41f7f5c428))

## [0.1.93](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.92...v0.1.93) (2026-09-27)


### Features

* **store:** durable recipe store and IPC (GOAL 1) ([415193d](https://github.com/special-place-ai-heaven/terminal-commander/commit/415193d2a11f8bda11a208cf11245146b280405e))

## [0.1.92](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.91...v0.1.92) (2026-09-27)


### Bug Fixes

* **mcp:** extend shell spawn ACK deadline past 5s ([eb9ea96](https://github.com/special-place-ai-heaven/terminal-commander/commit/eb9ea9657d109b14b8aba296c3355d02c8a1dd87))
* **mcp:** extend spawn ACK transport deadline past 5s ([8697610](https://github.com/special-place-ai-heaven/terminal-commander/commit/869761009f53d006d0200a73c3df578e357bc552))

## [0.1.91](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.90...v0.1.91) (2026-09-27)


### Bug Fixes

* **mcp:** argv-first tool descriptions (A2 tone) ([10c9664](https://github.com/special-place-ai-heaven/terminal-commander/commit/10c966420ce768d2c730796ee702ca4abc30d2df))
* **mcp:** steer ordinary commands to argv, not plain shell ([10c9664](https://github.com/special-place-ai-heaven/terminal-commander/commit/10c966420ce768d2c730796ee702ca4abc30d2df))

## [0.1.90](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.89...v0.1.90) (2026-09-27)


### Features

* **mcp:** teach argv on shell policy denies ([2ae8e8a](https://github.com/special-place-ai-heaven/terminal-commander/commit/2ae8e8ab221d3858ba0d2adac9d0c9af1325e5e5))


### Bug Fixes

* **ipc:** keep shell teach off the hot error path ([2ae8e8a](https://github.com/special-place-ai-heaven/terminal-commander/commit/2ae8e8ab221d3858ba0d2adac9d0c9af1325e5e5))

## [0.1.89](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.88...v0.1.89) (2026-09-27)


### Features

* **mcp:** advertise MCP 2026-07-28 only ([f05504e](https://github.com/special-place-ai-heaven/terminal-commander/commit/f05504e08a06ace5eeadfe919c92532bc6f31b70))
* **mcp:** advertise MCP 2026-07-28 only ([f05504e](https://github.com/special-place-ai-heaven/terminal-commander/commit/f05504e08a06ace5eeadfe919c92532bc6f31b70))


### Bug Fixes

* **mcp:** keep ServiceExt in scope for server.serve ([f05504e](https://github.com/special-place-ai-heaven/terminal-commander/commit/f05504e08a06ace5eeadfe919c92532bc6f31b70))

## [0.1.88](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.87...v0.1.88) (2026-09-27)


### Features

* **mcp:** compile the stdio adapter against rmcp 3.4.1 ([769be61](https://github.com/special-place-ai-heaven/terminal-commander/commit/769be61219dbbd966cec75c3ab50173531de3497))

## [0.1.87](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.86...v0.1.87) (2026-08-07)


### Features

* **daemon:** lost detection distinguishes a started job from an unknown id ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **daemon:** move reconstruction into the engine and pin evidence equality ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **daemon:** record abandonment for jobs still in flight at shutdown ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **ipc:** outcome_trust taxonomy and evidence-backed reconstruction ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **pty:** persist a job receipt with real evidence on PTY exit ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **store:** V0008 outcome evidence and the event-count conjunction fix ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **supervisor:** quiesce a stale daemon before replacing it ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))


### Bug Fixes

* **contract:** remove the dead lost variant, reconcile restarted, close the skew hole ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **daemon:** decline unobserved zeros; execute the quiesce fallback; retract a false backlog claim ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **daemon:** route command_status to the lane that owns the job ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))
* **daemon:** stop paths persist receipts; abandonment can never clobber a real one ([9310a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/9310a8373b69e70213728d7cf056e2b4c5c2a85f))

## [0.1.86](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.85...v0.1.86) (2026-07-17)


### Features

* **mcp:** upgrade compact facades to rmcp 1.8 ([0215329](https://github.com/special-place-ai-heaven/terminal-commander/commit/02153297f18fb1a080e71d9840ce52c082c32a2d))


### Bug Fixes

* **discovery:** advertise only policy-usable execution routes ([0215329](https://github.com/special-place-ai-heaven/terminal-commander/commit/02153297f18fb1a080e71d9840ce52c082c32a2d))
* **mcp:** preserve capped signals and truthful recovery ([0215329](https://github.com/special-place-ai-heaven/terminal-commander/commit/02153297f18fb1a080e71d9840ce52c082c32a2d))

## [0.1.85](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.84...v0.1.85) (2026-07-17)


### Bug Fixes

* **build:** rebuild release artifacts with Rust 1.97.1 ([71d3b62](https://github.com/special-place-ai-heaven/terminal-commander/commit/71d3b62f7d05006a982e134c5ac853a9ec28ecd0))

## [0.1.84](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.83...v0.1.84) (2026-07-16)


### Bug Fixes

* **daemon:** identity-gate bind-time pidfile claim; log pipe closes as benign ([0025fd7](https://github.com/special-place-ai-heaven/terminal-commander/commit/0025fd7113a6798d528a41124d46fdbe5d2c878e))
* **mcp:** accept singular pattern spelling for keyword rules ([0025fd7](https://github.com/special-place-ai-heaven/terminal-commander/commit/0025fd7113a6798d528a41124d46fdbe5d2c878e))
* **supervisor:** stop 15s focus-stealing terminal popups via native pid liveness ([0025fd7](https://github.com/special-place-ai-heaven/terminal-commander/commit/0025fd7113a6798d528a41124d46fdbe5d2c878e))

## [0.1.83](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.82...v0.1.83) (2026-07-15)


### Bug Fixes

* **mcp:** accept natural wait requests on compact run ([393a767](https://github.com/special-place-ai-heaven/terminal-commander/commit/393a767cd5d1a29719b0ae7585e72d65df6f3c3c))
* **mcp:** make remote readiness health-signaled ([a169066](https://github.com/special-place-ai-heaven/terminal-commander/commit/a1690669a515c267f05296670d92822c94bafad9))
* **mcp:** prevent environment discovery from timing out early ([393a767](https://github.com/special-place-ai-heaven/terminal-commander/commit/393a767cd5d1a29719b0ae7585e72d65df6f3c3c))

## [0.1.82](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.81...v0.1.82) (2026-07-15)


### Features

* **embed:** expose policy-filtered environment discovery in process ([612017d](https://github.com/special-place-ai-heaven/terminal-commander/commit/612017d99031317948447f1d9fd3185a0a858f9c))
* **files:** search bounded directory trees safely ([612017d](https://github.com/special-place-ai-heaven/terminal-commander/commit/612017d99031317948447f1d9fd3185a0a858f9c))
* **mcp:** accept natural rule and continuation inputs ([612017d](https://github.com/special-place-ai-heaven/terminal-commander/commit/612017d99031317948447f1d9fd3185a0a858f9c))


### Bug Fixes

* **discovery:** advertise only routes permitted by active policy ([612017d](https://github.com/special-place-ai-heaven/terminal-commander/commit/612017d99031317948447f1d9fd3185a0a858f9c))
* **ipc:** retry transient named-pipe absence until the call deadline ([612017d](https://github.com/special-place-ai-heaven/terminal-commander/commit/612017d99031317948447f1d9fd3185a0a858f9c))
* **output:** render ANSI-clean tails without mutating evidence ([612017d](https://github.com/special-place-ai-heaven/terminal-commander/commit/612017d99031317948447f1d9fd3185a0a858f9c))
* **release:** preserve every releasable crate change in release notes ([612017d](https://github.com/special-place-ai-heaven/terminal-commander/commit/612017d99031317948447f1d9fd3185a0a858f9c))
* **supervisor:** honor caller-selected daemon readiness deadlines ([612017d](https://github.com/special-place-ai-heaven/terminal-commander/commit/612017d99031317948447f1d9fd3185a0a858f9c))

## [0.1.81](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.80...v0.1.81) (2026-07-15)

Version 0.1.81 changes 28 files with 475 additions and 232 deletions from
v0.1.80.

### Windows adapter transport stability

* The Windows named-pipe accept loop now reaps completed connection tasks before
  creating its next pipe instance. This prevents a completed task from winning
  the same wait as a pending connection and dropping the newly accepted client
  ([63322a9](https://github.com/special-place-ai-heaven/terminal-commander/commit/63322a91d4dcdeee9a6b35f00d7185840adec6f4)).
* Intermittent adapter `read length: early eof` failures no longer interrupt an
  otherwise healthy daemon. Headless jobs remain daemon-owned across MCP
  interruption, so reconnecting recovers the original job without starting a
  duplicate process.

### Compact live runtime state

* `runtime_state` and `probe_list` now report only command and PTY probes that
  are starting or running. Exited, failed, cancelled, and stopped bindings no
  longer crowd the aggregate live view.
* `runtime_state` includes only buckets referenced by live probes instead of
  hundreds of retained historical buckets. Explicit per-job lifecycle lookups
  remain available, and file-watch and active-rule reporting are unchanged
  ([63322a9](https://github.com/special-place-ai-heaven/terminal-commander/commit/63322a91d4dcdeee9a6b35f00d7185840adec6f4)).

### Public documentation accuracy

* README now describes the current five-facade compact surface, 51-tool full
  surface, environment-discovery beachhead, installation paths, configuration,
  recovery behavior, and operating limits as current product facts.
* The MCP contract, integration index, omni playbook, roadmap, specification,
  and IPC protocol descriptions now use the same current tool counts and
  capability boundaries, including audit reads and subscriptions
  ([333f5c8](https://github.com/special-place-ai-heaven/terminal-commander/commit/333f5c8)).

### Release packaging

* Workspace crate versions, the npm wrapper and lockfile, and all five native
  platform package manifests are synchronized at 0.1.81
  ([ab962d2](https://github.com/special-place-ai-heaven/terminal-commander/commit/ab962d2),
  [67f5a19](https://github.com/special-place-ai-heaven/terminal-commander/commit/67f5a19)).

## [0.1.80](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.79...v0.1.80) (2026-07-14)

Version 0.1.80 changes 43 files with 1,731 additions and 244 deletions.

### Environment discovery and execution beachheads

* `system_discover` now returns a bounded `daemon.environment` snapshot with
  OS/architecture, terminal evidence, installed shell paths and versions, WSL
  state, common tool probes, ranked `access_routes`, and a confirmed
  `beachhead` containing the exact argv template an LLM can follow
  ([1ee64aa](https://github.com/special-place-ai-heaven/terminal-commander/commit/1ee64aad00aab7e29d523a48b23e8ce06c3ed01e)).
* Windows discovery probes PowerShell 7, Bash, Windows PowerShell, cmd, and WSL.
  Unix/macOS discovery probes Bash, sh, zsh, fish, and PowerShell. Common tools
  include Git, ripgrep, grep, sed, awk, tail, head, curl, jq, Python, Node.js,
  npm, Cargo, rustc, Go, .NET, Java, CMake, Make, Docker, and GitHub CLI.
* An interpreter becomes an access route only after a bounded sentinel command
  succeeds; finding an executable path alone is insufficient. WSL is promoted
  only after a sentinel crosses the distribution boundary successfully.
* Probes run concurrently with a two-second per-process bound. Captured version
  text is credential-redacted, stripped of control characters, and capped at
  160 characters; WSL distribution output is capped at 16 entries.
* Terminal evidence covers Windows Terminal, `TERM_PROGRAM` and version,
  ConEmu, `TERM`, CI, and interactivity. IPC adds the `ProgramProbe`,
  `TerminalProbe`, `WslProbe`, `AccessRoute`, and `HostEnvironment` types.

### Route-aware shell execution

* `shell_exec` without an explicit shell now follows the highest-ranked
  confirmed host route. Launch shapes are interpreter-correct: POSIX uses
  `-lc`, PowerShell uses `-NoLogo -NoProfile -NonInteractive -Command`, cmd uses
  `/D /S /C`, and WSL uses `wsl -e sh -lc`.
* Explicit shell overrides remain authoritative. If discovery yields no route,
  the fallback is `/bin/sh` on Unix and `cmd.exe` on Windows.
* Audit metadata locates and redacts the actual shell-line argument for each
  interpreter family instead of assuming a fixed argv index.
* Compact tool guidance now directs callers to `system_discover` and its
  beachhead. It also explains that shell-side `tail`, `head`, or `grep` removes
  evidence before Terminal Commander can observe it, and points callers to
  rules, bounded output tails, and file search instead.

### Conventional local configuration

* When `--config` is omitted, the daemon automatically loads
  `<selected-data-dir>/terminal-commander.toml`; a missing file keeps the
  built-in defaults.
* Explicit `--config` remains authoritative. An explicit `--data-dir` remains
  authoritative over `daemon.data_dir` inside the file, preventing the
  supervisor and daemon from selecting different endpoints.
* Operators can now keep durable local policy such as `allow_shell` in the
  conventional per-session data directory without custom launch arguments.

### Daemon and MCP self-healing

* Cached daemon availability is no longer permanent. A bounded Health re-probe
  can clear stale unavailable state, and concurrent callers share one recovery
  attempt.
* The adapter retains its startup supervisor plan and `allow_spawn` decision.
  When Health fails, it can run supervisor recovery and return structured
  recovery status.
* A transport loss during a call invalidates cached availability and returns a
  structured transport-loss contract. Idempotent requests may retry once after
  recovery; mutating requests are never resent automatically and instead point
  callers to `command_status` or `runtime_state` for reconciliation.
* Daemon failures surface as structured `daemon_unavailable` errors with
  recovery, remedy, and transport detail rather than opaque internal errors.
  `health` and `system_discover` remain callable during version skew.

### Live daemon version-skew recovery

* Version skew is refreshed before guarded tools. A matching daemon clears
  stale skew, a different daemon refreshes it, and a failed or empty probe
  preserves the last trustworthy result.
* The refresh path now uses the lightweight Health method, bounded to 750 ms,
  instead of the more expensive environment discovery request. This also fixes
  the Linux release-gate regression in the recovery suite
  ([ba68d96](https://github.com/special-place-ai-heaven/terminal-commander/commit/ba68d96650cd8a509bdf09b86d1622af8fc85190)).

### IPC compatibility

* `DiscoverResponse.environment` is additive and has a serde default, so
  responses from older daemons still decode. The larger host snapshot is boxed
  without changing its JSON representation, and the new probe/route types are
  re-exported for clients.

### Compact and full MCP smoke coverage

* The OMNI smoke runner now reads `tools/list` and routes legacy granular calls
  through the five compact facades (`command`, `session`, `files`, `registry`,
  and `status`) when granular names are unavailable.
* The runner preserves direct granular calls on the full surface and translates
  compact shell waits from `grace_ms` to `wait_ms`.
* Portable Python executables replace bare `echo` fixtures. Tests cover every
  facade mapping, full-surface preservation, translation, and output behavior.

### Verification

* Added bounded environment tests for paths, status, route ordering, beachhead
  selection, WSL promotion, and interpreter-family launch shapes.
* Added IPC round-trip and legacy-decode coverage for the environment payload,
  plus live MCP assertions for the returned access routes.
* Added recovery coverage for unavailable-to-available transitions, concurrent
  recovery, matching-version re-probes, stale-skew clearing, transport loss,
  and supervisor fallback.
* Updated README, policy, MCP tool-surface, and shell-runtime documentation to
  describe conventional config, route discovery, and shell selection. A stale
  branch-name audit was also removed from the repository
  ([8029884](https://github.com/special-place-ai-heaven/terminal-commander/commit/8029884db4c1532b2e3828e73bc69ba1e4b8bb3b)).

### Compatibility notes

* On Windows, an omitted shell now normally selects a confirmed PowerShell 7
  route rather than assuming Bash. Callers should use the returned beachhead
  syntax or provide an explicit shell override.
* Discovery does not bypass `allow_shell`, session, remote, or privileged policy
  gates. The wire change is additive and backward-compatible.

### Published artifacts

* npm: `terminal-commander`, `@terminal-commander/linux-x64`,
  `@terminal-commander/linux-arm64`, `@terminal-commander/windows-x64`,
  `@terminal-commander/mac-x64`, and `@terminal-commander/mac-arm64`.
* crates.io: `terminal-commander-core`, `terminal-commander-sifters`,
  `terminal-commander-probes`, `terminal-commander-store`,
  `terminal-commander-supervisor`, `terminal-commander-ipc`,
  `terminal-commanderd`, and `terminal-commander-mcp`.
* The release workflow passed every Linux and Windows gate, all five native
  platform builds, npm publication and verification, the eight-crate Cargo
  publication chain, and the final release verdict
  ([workflow run](https://github.com/special-place-ai-heaven/terminal-commander/actions/runs/29337130815)).

## [0.1.79](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.78...v0.1.79) (2026-07-11)


### Bug Fixes

* harden policy, liveness, and audit observability ([5b7fd37](https://github.com/special-place-ai-heaven/terminal-commander/commit/5b7fd37be1cf17ee84d7ab73b908e3eabb1e54d5))

## [0.1.78](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.77...v0.1.78) (2026-07-11)


### Bug Fixes

* make Cargo publishing resilient to registry outages ([5146274](https://github.com/special-place-ai-heaven/terminal-commander/commit/51462744c2eb5f52c7bf2a5db43736449d28dacd))

## [0.1.77](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.76...v0.1.77) (2026-07-11)


### Bug Fixes

* fail release runs on incomplete pipelines ([19e257b](https://github.com/special-place-ai-heaven/terminal-commander/commit/19e257b9a8d5623c2f6dc2562f4f505bfd658076))

## [0.1.76](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.75...v0.1.76) (2026-07-11)


### Bug Fixes

* make updater and release pipeline hermetic ([4a4d394](https://github.com/special-place-ai-heaven/terminal-commander/commit/4a4d39413ae0d8d73bf8187ca1d44a5c991be3ac))
* make wrapper test discovery cross-platform ([cc6df30](https://github.com/special-place-ai-heaven/terminal-commander/commit/cc6df30e7ed441183e8bcea0e9b68b51433ca3b3))

## [0.1.75](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.74...v0.1.75) (2026-07-11)


### Bug Fixes

* 2 crate fixes -- harden runtime detection and daemon recovery (+1 more) ([373a13e](https://github.com/special-place-ai-heaven/terminal-commander/commit/373a13eee35e016b71547d912919ed610405d320))
* harden runtime detection and daemon recovery ([48a699b](https://github.com/special-place-ai-heaven/terminal-commander/commit/48a699bc28c5bf13372ad2f6022c58914f8a7c4b))

## [0.1.74](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.73...v0.1.74) (2026-07-10)


### Bug Fixes

* clarify compact facade recovery contracts ([#148](https://github.com/special-place-ai-heaven/terminal-commander/issues/148)) ([594f879](https://github.com/special-place-ai-heaven/terminal-commander/commit/594f879afd97ef4a24c0a40c6eaff7807ccb980c))

## [0.1.73](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.72...v0.1.73) (2026-07-03)


### Features

* 14 crate fixes -- integrate release-please main (v0.1.72) before promoting to main (+13 more) ([e3d03cd](https://github.com/special-place-ai-heaven/terminal-commander/commit/e3d03cdbb2ce309f63963fd953fdf9013d014f5e))

## [0.1.72](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.71...v0.1.72) (2026-07-02)


### Bug Fixes

* 2 crate fixes -- align mcp_stdio envelope test with transport_detail contract (+1 more) ([39cd989](https://github.com/special-place-ai-heaven/terminal-commander/commit/39cd989746575d140700d30cbd01bedd0a8cb64e))
* **ipc,mcp:** stop misreporting a healthy daemon as unavailable (P1.0f) ([021cf55](https://github.com/special-place-ai-heaven/terminal-commander/commit/021cf55d539863667ffe93dcf0fda5ae1fbaf5cd))

## [0.1.71](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.70...v0.1.71) (2026-07-02)


### Bug Fixes

* 12 crate fixes -- make Windows-host test runs honest (+11 more) ([be87f70](https://github.com/special-place-ai-heaven/terminal-commander/commit/be87f70d1c4e2216d971bf1891f51d0a7dd036e3))
* 13 crate fixes -- const fn on the non-Windows argv0 resolver stub (linux clippy gate) (+12 more) ([d51f056](https://github.com/special-place-ai-heaven/terminal-commander/commit/d51f05609e42285b4113e8eea6018b3598fe9781))
* 14 crate fixes -- clear linux clippy lints in bench_events_since harness (+13 more) ([b4e4bdc](https://github.com/special-place-ai-heaven/terminal-commander/commit/b4e4bdc3e29991bb262ec69f0ec4c892e32a649a))

## [0.1.70](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.69...v0.1.70) (2026-06-29)


### Bug Fixes

* 3 crate fixes -- apply cargo fmt to skew handshake code (linux fmt gate) (+2 more) ([0473c43](https://github.com/special-place-ai-heaven/terminal-commander/commit/0473c43ff8325670fdd247400dbd2c69a055ad16))
* **bootstrap:** make WSL runtime gate version-aware, swap stale daemon on skew ([d1ec657](https://github.com/special-place-ai-heaven/terminal-commander/commit/d1ec657636e63fb41f0eb205bf92fe674330397a))
* WSL version-skew daemon_unavailable + honest skew error + truthful diagnostics ([92355c8](https://github.com/special-place-ai-heaven/terminal-commander/commit/92355c8525bfa35a9c209a7fec536e1bdc566e22))

## [0.1.69](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.68...v0.1.69) (2026-06-25)


### Bug Fixes

* **mcp:** drop top-level allOf from facade inputSchema (Anthropic API rejects it) ([#141](https://github.com/special-place-ai-heaven/terminal-commander/issues/141)) ([bc70ebd](https://github.com/special-place-ai-heaven/terminal-commander/commit/bc70ebd0cca03e9814a415e706a50b8d2d555c15))

## [0.1.68](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.67...v0.1.68) (2026-06-25)


### Bug Fixes

* **harness:** never write a bare MCP command on Windows (shell:false ENOENT) ([c0b695b](https://github.com/special-place-ai-heaven/terminal-commander/commit/c0b695bb3ea3b085f1a482b958f1e4ec93e7be24))

## [0.1.67](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.66...v0.1.67) (2026-06-25)


### Bug Fixes

* **harness:** auto-register absolute-path MCP entry into all harnesses ([393f89c](https://github.com/special-place-ai-heaven/terminal-commander/commit/393f89ca4dacb72d8feb0b699272c58bdf76945c))

## [0.1.66](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.65...v0.1.66) (2026-06-25)


### Features

* **cli:** add `restart` verb that forces a daemon replace (F3) ([54d70f7](https://github.com/special-place-ai-heaven/terminal-commander/commit/54d70f7d6d3b138a5d7308aee1667ae50b659aca))
* **cli:** npm postinstall daemon-replace (best-effort) ([aee8f94](https://github.com/special-place-ai-heaven/terminal-commander/commit/aee8f94de76d69033d0132a5324fe58cf03ee8c7))
* **harness:** mint and export per-harness TC_SESSION (F1 wiring phase 1) ([ee8614f](https://github.com/special-place-ai-heaven/terminal-commander/commit/ee8614feeaf8b5d540d11eaee18539f31c813e41))
* **harness:** mirror 'default' token reservation in JS validator ([6a6ee9f](https://github.com/special-place-ai-heaven/terminal-commander/commit/6a6ee9fac8790fcc178f81f1540b76510a2827bd))
* release Rust crate changes ([36e884a](https://github.com/special-place-ai-heaven/terminal-commander/commit/36e884a39fc19e1336682c83224ec1980ca7529f))
* release Rust crate changes ([cc0f2f2](https://github.com/special-place-ai-heaven/terminal-commander/commit/cc0f2f238472fccd6399e646be20b58d7f2e6b46))
* release Rust crate changes ([38bdf2e](https://github.com/special-place-ai-heaven/terminal-commander/commit/38bdf2e30bb7c5d788be38576e7c08ef5bdf43fb))
* release Rust crate changes ([c9046af](https://github.com/special-place-ai-heaven/terminal-commander/commit/c9046aff66c14a801796788cb02c5cff57e85d52))
* release Rust crate changes ([442e2c0](https://github.com/special-place-ai-heaven/terminal-commander/commit/442e2c015752553361898d72f13a89c80311efc3))
* release Rust crate changes ([9c87923](https://github.com/special-place-ai-heaven/terminal-commander/commit/9c87923ba20038b02bf3af2c9378d44711f4f46c))
* release Rust crate changes ([ec9fc6d](https://github.com/special-place-ai-heaven/terminal-commander/commit/ec9fc6d6f72ea62dd060dd6da8c168c6d407d8a8))
* release Rust crate changes ([a234f34](https://github.com/special-place-ai-heaven/terminal-commander/commit/a234f34af39a211509e61214f39858838bd776af))
* release Rust crate changes ([b1bf11f](https://github.com/special-place-ai-heaven/terminal-commander/commit/b1bf11f6bd5c0262df0ce704bafda8105cf0f35c))
* release Rust crate changes ([3e652cf](https://github.com/special-place-ai-heaven/terminal-commander/commit/3e652cf575e97ac74d86e07dc41bf24e1a731fe5))
* release Rust crate changes ([c1581b9](https://github.com/special-place-ai-heaven/terminal-commander/commit/c1581b9a030611a191af0d82c7afe63b891715de))
* release Rust crate changes ([8e758d9](https://github.com/special-place-ai-heaven/terminal-commander/commit/8e758d9063c9c14cbbb1b91753dfa5cb957777dc))
* release Rust crate changes ([e4a3f48](https://github.com/special-place-ai-heaven/terminal-commander/commit/e4a3f48f720d23b5077997fb0a1f16e4537c6172))
* release Rust crate changes ([90a417d](https://github.com/special-place-ai-heaven/terminal-commander/commit/90a417dac37d626a3b09f266f623a6bbdd1ba9cb))
* release Rust crate changes ([211bc09](https://github.com/special-place-ai-heaven/terminal-commander/commit/211bc09cafba9e583ee55cd3592a2a882112def2))
* release Rust crate changes ([2033188](https://github.com/special-place-ai-heaven/terminal-commander/commit/2033188234ff938004806caced2ed50b1927ec6a))
* release Rust crate changes ([e2b40ae](https://github.com/special-place-ai-heaven/terminal-commander/commit/e2b40aeab79712cdff96fce6bf546cda6ecb5f70))
* release Rust crate changes ([ffb82ea](https://github.com/special-place-ai-heaven/terminal-commander/commit/ffb82ea740acc92e4f52f5622f83bebec7ebfc7d))
* release Rust crate changes ([fc022b7](https://github.com/special-place-ai-heaven/terminal-commander/commit/fc022b7421962147aed14cbb12bc1f71da6dd294))
* release Rust crate changes ([fdaa615](https://github.com/special-place-ai-heaven/terminal-commander/commit/fdaa615ee9ec56718fec3ebb5505ea44e2f44508))
* release Rust crate changes ([b3e5a9f](https://github.com/special-place-ai-heaven/terminal-commander/commit/b3e5a9f00d0f25d0cc7b1558f42b4ebcefc0fb76))
* release Rust crate changes ([22ec50a](https://github.com/special-place-ai-heaven/terminal-commander/commit/22ec50a521788831f34e8b33b1b5a17fe5ca7d52))
* release Rust crate changes ([dc66969](https://github.com/special-place-ai-heaven/terminal-commander/commit/dc669696c4c09e54c5af312e6448ac489f97143e))
* release Rust crate changes ([efdb79d](https://github.com/special-place-ai-heaven/terminal-commander/commit/efdb79d01370a4b651d25efedb576aa51f12dcdb))
* release Rust crate changes ([6178805](https://github.com/special-place-ai-heaven/terminal-commander/commit/617880510dcd8a3b2b64e9759695341d1be3b0c0))
* release Rust crate changes ([c092260](https://github.com/special-place-ai-heaven/terminal-commander/commit/c09226055ba06dfdf85e29f2f71843923ecf7879))
* release Rust crate changes ([3d913e7](https://github.com/special-place-ai-heaven/terminal-commander/commit/3d913e7019fbe2e0224fec98a006a81e92f1a179))
* release Rust crate changes ([6575cf3](https://github.com/special-place-ai-heaven/terminal-commander/commit/6575cf318730ffa6327fe8d02a86ab909e1022db))
* release Rust crate changes ([59d6753](https://github.com/special-place-ai-heaven/terminal-commander/commit/59d6753baa99a9cbdb72cf3d66a7e8da094684e8))
* **setup:** add `--surface compact|full` to write TC_SURFACE into harness MCP env ([3ceeea8](https://github.com/special-place-ai-heaven/terminal-commander/commit/3ceeea8600518a406af24e2974e4ae5f63b9fac3))
* **setup:** wire TC_SESSION/TC_SURFACE/TC_WSL_DISTRO into Codex MCP config ([e2ca060](https://github.com/special-place-ai-heaven/terminal-commander/commit/e2ca060bfe58e7191e6b55b44c2222571fe240ad))
* Subscriptions Phase 2 + Phase 3 (stream bridge, notifications, tags, seek, fairness) ([#83](https://github.com/special-place-ai-heaven/terminal-commander/issues/83)) ([c9c07bf](https://github.com/special-place-ai-heaven/terminal-commander/commit/c9c07bfbabe1866ef0e661840dcdf86f2da35a23))
* **windows:** user-space launch hardening — direct-exe config + logon prestart + Scoop ([0573fbe](https://github.com/special-place-ai-heaven/terminal-commander/commit/0573fbe3716ad1c7cdf483bd4b990c85902261be))
* **wsl:** forward TC_SESSION across the WSL bridge via WSLENV (F1 phase 2) ([f5da5c4](https://github.com/special-place-ai-heaven/terminal-commander/commit/f5da5c4cdc2a2758fe21b5ba792b8decbcb1424b))
* **wsl:** rebuild WSLENV from TC-only allowlist (drop ambient; closes WSL_SUDO_CREDENTIAL leak) ([802982c](https://github.com/special-place-ai-heaven/terminal-commander/commit/802982c5ed7322fccf34e0b10fbb57dc9951492e))


### Bug Fixes

* address two-reviewer code-review findings (codex + senior reviewer) ([a46629f](https://github.com/special-place-ai-heaven/terminal-commander/commit/a46629ffc97f944c5b890521a7172b2192aa501d))
* advertise command_output_tail in discovery + route restart through bin shim (review) ([6279bf3](https://github.com/special-place-ai-heaven/terminal-commander/commit/6279bf3393063c39d300c062e696ef516b5071b9))
* clear deferred correctness/security/trust backlog (12 findings + CI footgun + polish) ([#86](https://github.com/special-place-ai-heaven/terminal-commander/issues/86)) ([272e644](https://github.com/special-place-ai-heaven/terminal-commander/commit/272e6448094414ac184cff3068be86ccc903c0f2))
* **cli:** drop postinstall daemon-replace (violated av-safe passive-install invariant) ([58c28d2](https://github.com/special-place-ai-heaven/terminal-commander/commit/58c28d2aa0f336c038869ce62cca4e8fc19970c8))
* correctness & trust hardening across the workspace (audits 2026-05-29 + 2026-06-01) ([#68](https://github.com/special-place-ai-heaven/terminal-commander/issues/68)) ([7d839ed](https://github.com/special-place-ai-heaven/terminal-commander/commit/7d839edb022aa38093913f83c81809c9caff281d))
* **cursor:** generate portable MCP command, no leaked \Users path ([9c8392c](https://github.com/special-place-ai-heaven/terminal-commander/commit/9c8392c7e36580849f80e588abcb2ee7be1c31a2))
* **daemon:** list PTY jobs in unified runtime view on Windows ([#129](https://github.com/special-place-ai-heaven/terminal-commander/issues/129)) ([e2e1bc4](https://github.com/special-place-ai-heaven/terminal-commander/commit/e2e1bc4d4d2b572a14f18804b04493226babc7a0))
* **harness:** atomic config writes fsync + scope-check on every writer ([37339fa](https://github.com/special-place-ai-heaven/terminal-commander/commit/37339fab8e316feb5a2c4c1b1bef79715f41d495))
* **harness:** atomic config writes fsync + scope-check on every writer ([122f7f6](https://github.com/special-place-ai-heaven/terminal-commander/commit/122f7f6534ea7e1573db2748c43423432531db07))
* release Rust crate changes ([f7b3421](https://github.com/special-place-ai-heaven/terminal-commander/commit/f7b3421335dc55a2df64c80f4dfa151c3b6abdf0))
* release Rust crate changes ([585a3a8](https://github.com/special-place-ai-heaven/terminal-commander/commit/585a3a8c4d845782d61484eb55b561a79a0d4362))
* release Rust crate changes ([3277b0d](https://github.com/special-place-ai-heaven/terminal-commander/commit/3277b0d85b655e3d607ea297ed9d457ce38bc08f))
* release Rust crate changes ([718fb25](https://github.com/special-place-ai-heaven/terminal-commander/commit/718fb2578ae84701338134cf9830cd1ae5d09ab6))
* release Rust crate changes ([164844c](https://github.com/special-place-ai-heaven/terminal-commander/commit/164844cacb2c71f69206571c0cdf7c24355c886b))
* release Rust crate changes ([e95c5f0](https://github.com/special-place-ai-heaven/terminal-commander/commit/e95c5f039a3145cfe17ddb7392a26a4add5d3195))
* release Rust crate changes ([0a05ed4](https://github.com/special-place-ai-heaven/terminal-commander/commit/0a05ed4b6b9b3ac77995e1bf3576857e8e0c4388))
* release Rust crate changes ([070e2ff](https://github.com/special-place-ai-heaven/terminal-commander/commit/070e2ff2652403f23ed1716b5fe870a4ae922d17))
* release Rust crate changes ([bedc491](https://github.com/special-place-ai-heaven/terminal-commander/commit/bedc491eab684d97eac1a57fc7f4d095ddf229f3))
* release Rust crate changes ([777d956](https://github.com/special-place-ai-heaven/terminal-commander/commit/777d956fad3dc862901685cff2be474b61b6475e))
* release Rust crate changes ([9cd97ce](https://github.com/special-place-ai-heaven/terminal-commander/commit/9cd97cec079dda2d7f90628d54817727b3fae61d))
* release Rust crate changes ([b06a9bd](https://github.com/special-place-ai-heaven/terminal-commander/commit/b06a9bdf9f144874492f2d6b6d7d72dcf9994072))
* release Rust crate changes ([1554449](https://github.com/special-place-ai-heaven/terminal-commander/commit/15544496b8b9e2665c72799e7c547e2a8c94399b))
* release Rust crate changes ([28b0d51](https://github.com/special-place-ai-heaven/terminal-commander/commit/28b0d510752a84370b3b5958ed79b7590f682781))
* release Rust crate changes ([2c02ebc](https://github.com/special-place-ai-heaven/terminal-commander/commit/2c02ebcedecf014f6481c64dc7e3cf66fbfebcb1))
* release Rust crate changes ([bb183c8](https://github.com/special-place-ai-heaven/terminal-commander/commit/bb183c8783191f60de6aa97a544d823145a61844))
* release Rust crate changes ([9bfd092](https://github.com/special-place-ai-heaven/terminal-commander/commit/9bfd0929047e62b36df5b4abb4544921880c0916))
* release Rust crate changes ([501448b](https://github.com/special-place-ai-heaven/terminal-commander/commit/501448bf69580897ebebe19f28a9985a3e47308a))
* release Rust crate changes ([dfe73ad](https://github.com/special-place-ai-heaven/terminal-commander/commit/dfe73adef84e3b9e2236725108f2070a04c0cedc))
* release Rust crate changes ([af26888](https://github.com/special-place-ai-heaven/terminal-commander/commit/af268880185b1c1bb18efdb78ec144c4102375e8))
* release Rust crate changes ([949c322](https://github.com/special-place-ai-heaven/terminal-commander/commit/949c322779f59404fc724bb79cce6b73c10b03b6))
* release Rust crate changes ([4665ac2](https://github.com/special-place-ai-heaven/terminal-commander/commit/4665ac2ca6ba303af82a1e70d6a781adcf2386c4))
* release Rust crate changes ([98a45b7](https://github.com/special-place-ai-heaven/terminal-commander/commit/98a45b7058fa25525a9c25e3365aac70e891c44a))
* release Rust crate changes ([74ba620](https://github.com/special-place-ai-heaven/terminal-commander/commit/74ba620ae82accfc5243b9cb76e4165a5f9bc440))
* release Rust crate changes ([371f33b](https://github.com/special-place-ai-heaven/terminal-commander/commit/371f33bbc1ec2a649d72f945ec8449aac359795c))
* release Rust crate changes ([0b22480](https://github.com/special-place-ai-heaven/terminal-commander/commit/0b224802733f03c4398f4f73bbcd01aff729dfeb))
* release Rust crate changes ([fdf60a3](https://github.com/special-place-ai-heaven/terminal-commander/commit/fdf60a3bcc83a9b807eb2ccde31174fb304ae27b))
* release Rust crate changes ([2d69a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/2d69a83ea6319082fc4678d91abb842c130e0b2a))
* release Rust crate changes ([55e5ae8](https://github.com/special-place-ai-heaven/terminal-commander/commit/55e5ae8194aed4d8e5f6b174d93075602b77af51))
* round-1 trust/security hardening from external code review ([#77](https://github.com/special-place-ai-heaven/terminal-commander/issues/77)) ([f4e891d](https://github.com/special-place-ai-heaven/terminal-commander/commit/f4e891dc743ce8600c7312546a0c1def420a45a7))
* **tests:** unique per-process TC_SESSION tokens; probe retries pipe instance-gap; npm WSL env leak; honest cargo.warning labels (S6,S7,S9) ([fb56f26](https://github.com/special-place-ai-heaven/terminal-commander/commit/fb56f267b4349af2ee57709ff31b8f5e25c1a7fb))
* tighten error/diagnostic correctness (M4 M5 M6 M7) ([fc0d38a](https://github.com/special-place-ai-heaven/terminal-commander/commit/fc0d38a19ef0530dc678c48bfac038cd45cd009a))
* **update:** widen preflight scope to the whole npm package dir ([984fcb3](https://github.com/special-place-ai-heaven/terminal-commander/commit/984fcb303f2106c049fbf945783f3f4c0018cb6b))
* **windows:** user-space AV-safety — behave like a developer, not a vendor ([#91](https://github.com/special-place-ai-heaven/terminal-commander/issues/91)) ([98826e6](https://github.com/special-place-ai-heaven/terminal-commander/commit/98826e648a1cc2b307deb30f76d72f4e55954029))

## [0.1.65](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.64...v0.1.65) (2026-06-25)


### Bug Fixes

* **daemon:** list PTY jobs in unified runtime view on Windows ([#129](https://github.com/special-place-ai-heaven/terminal-commander/issues/129)) ([e2e1bc4](https://github.com/special-place-ai-heaven/terminal-commander/commit/e2e1bc4d4d2b572a14f18804b04493226babc7a0))


### Build System

* **release:** derive the synthetic crates-trigger commit message from the real crate subjects so generated changelogs describe the actual fixes ([#131](https://github.com/special-place-ai-heaven/terminal-commander/issues/131)) ([9de5472](https://github.com/special-place-ai-heaven/terminal-commander/commit/9de5472))

## [0.1.64](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.63...v0.1.64) (2026-06-25)


### Bug Fixes

* **probes:** reap self-exiting ConPTY child exit on Windows so a finished PTY job reports `exited`/`exit_code` instead of hanging in `running` until stop ([7507bb4](https://github.com/special-place-ai-heaven/terminal-commander/commit/7507bb4)), with a CI-default regression test for the bounded drain ([1d92266](https://github.com/special-place-ai-heaven/terminal-commander/commit/1d92266))
* **mcp:** action-scoped required fields in the compact facade schema so each action advertises only its own params (no phantom fields), keeping the root a flat object for strict clients ([e522274](https://github.com/special-place-ai-heaven/terminal-commander/commit/e522274))
* **mcp:** session/snapshot tools on Windows return a caller-routable `unsupported_platform` error (`-32602`) instead of `-32603 internal` ([f4368c7](https://github.com/special-place-ai-heaven/terminal-commander/commit/f4368c7))
* **mcp:** add `signals_capped` to the `run_and_watch` result so truncation at `max_signals` is explicit ([2ee81af](https://github.com/special-place-ai-heaven/terminal-commander/commit/2ee81af))
* **daemon:** structured `program_not_found` receipt for a missing program (`-32602` with `error_kind`/`argv0`) instead of an internal error ([4b803ea](https://github.com/special-place-ai-heaven/terminal-commander/commit/4b803ea)), with `argv0` carried as a typed IPC field rather than parsed from prose ([ce0bfdd](https://github.com/special-place-ai-heaven/terminal-commander/commit/ce0bfdd))
* **daemon:** live `frames_total`/`bytes_total` for PTY jobs ([1c4e9cd](https://github.com/special-place-ai-heaven/terminal-commander/commit/1c4e9cd)) and for file watches ([b4b8129](https://github.com/special-place-ai-heaven/terminal-commander/commit/b4b8129)) (previously read 0 while output flowed)
* **daemon:** surface `stream_mismatch` in `registry_test` when a rule's regex matches but its stream filter excludes the sample ([c01f526](https://github.com/special-place-ai-heaven/terminal-commander/commit/c01f526))
* **daemon:** center the `file_search` snippet on the match so a hit past the snippet budget stays visible ([cbe755f](https://github.com/special-place-ai-heaven/terminal-commander/commit/cbe755f))
* **sifters:** widen the warning heuristic to catch bare `WARN` (not just `WARNING`) ([c3cf469](https://github.com/special-place-ai-heaven/terminal-commander/commit/c3cf469))

## [0.1.63](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.62...v0.1.63) (2026-06-24)


### Bug Fixes

* **harness:** atomic config writes fsync + scope-check on every writer ([37339fa](https://github.com/special-place-ai-heaven/terminal-commander/commit/37339fab8e316feb5a2c4c1b1bef79715f41d495))
* **harness:** atomic config writes fsync + scope-check on every writer ([122f7f6](https://github.com/special-place-ai-heaven/terminal-commander/commit/122f7f6534ea7e1573db2748c43423432531db07))

## [0.1.62](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.61...v0.1.62) (2026-06-24)


### Features

* **setup:** wire TC_SESSION/TC_SURFACE/TC_WSL_DISTRO into Codex MCP config ([e2ca060](https://github.com/special-place-ai-heaven/terminal-commander/commit/e2ca060bfe58e7191e6b55b44c2222571fe240ad))

## [0.1.61](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.60...v0.1.61) (2026-06-24)


### Features

* **setup:** add `--surface compact|full` to write TC_SURFACE into harness MCP env ([3ceeea8](https://github.com/special-place-ai-heaven/terminal-commander/commit/3ceeea8600518a406af24e2974e4ae5f63b9fac3))

## [0.1.60](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.59...v0.1.60) (2026-06-24)


### Bug Fixes

* release Rust crate changes ([718fb25](https://github.com/special-place-ai-heaven/terminal-commander/commit/718fb2578ae84701338134cf9830cd1ae5d09ab6))

## [0.1.59](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.58...v0.1.59) (2026-06-24)


### Features

* release Rust crate changes ([36e884a](https://github.com/special-place-ai-heaven/terminal-commander/commit/36e884a39fc19e1336682c83224ec1980ca7529f))

## [0.1.58](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.57...v0.1.58) (2026-06-24)


### Features

* release Rust crate changes ([cc0f2f2](https://github.com/special-place-ai-heaven/terminal-commander/commit/cc0f2f238472fccd6399e646be20b58d7f2e6b46))

## [0.1.57](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.56...v0.1.57) (2026-06-24)


### Bug Fixes

* release Rust crate changes ([164844c](https://github.com/special-place-ai-heaven/terminal-commander/commit/164844cacb2c71f69206571c0cdf7c24355c886b))

## [0.1.56](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.55...v0.1.56) (2026-06-23)


### Bug Fixes

* release Rust crate changes ([e95c5f0](https://github.com/special-place-ai-heaven/terminal-commander/commit/e95c5f039a3145cfe17ddb7392a26a4add5d3195))

## [0.1.55](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.54...v0.1.55) (2026-06-23)


### Features

* release Rust crate changes ([38bdf2e](https://github.com/special-place-ai-heaven/terminal-commander/commit/38bdf2e30bb7c5d788be38576e7c08ef5bdf43fb))

## [0.1.54](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.53...v0.1.54) (2026-06-19)


### Bug Fixes

* release Rust crate changes ([0a05ed4](https://github.com/special-place-ai-heaven/terminal-commander/commit/0a05ed4b6b9b3ac77995e1bf3576857e8e0c4388))

## [0.1.53](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.52...v0.1.53) (2026-06-19)


### Bug Fixes

* release Rust crate changes ([070e2ff](https://github.com/special-place-ai-heaven/terminal-commander/commit/070e2ff2652403f23ed1716b5fe870a4ae922d17))

## [0.1.52](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.51...v0.1.52) (2026-06-19)


### Features

* release Rust crate changes ([c9046af](https://github.com/special-place-ai-heaven/terminal-commander/commit/c9046aff66c14a801796788cb02c5cff57e85d52))

## [0.1.51](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.50...v0.1.51) (2026-06-18)


### Features

* release Rust crate changes ([442e2c0](https://github.com/special-place-ai-heaven/terminal-commander/commit/442e2c015752553361898d72f13a89c80311efc3))


### Bug Fixes

* release Rust crate changes ([bedc491](https://github.com/special-place-ai-heaven/terminal-commander/commit/bedc491eab684d97eac1a57fc7f4d095ddf229f3))

## [0.1.50](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.49...v0.1.50) (2026-06-17)


### Features

* release Rust crate changes ([9c87923](https://github.com/special-place-ai-heaven/terminal-commander/commit/9c87923ba20038b02bf3af2c9378d44711f4f46c))

## [0.1.49](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.48...v0.1.49) (2026-06-10)


### Bug Fixes

* release Rust crate changes ([777d956](https://github.com/special-place-ai-heaven/terminal-commander/commit/777d956fad3dc862901685cff2be474b61b6475e))

## [0.1.48](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.47...v0.1.48) (2026-06-10)


### Features

* release Rust crate changes ([ec9fc6d](https://github.com/special-place-ai-heaven/terminal-commander/commit/ec9fc6d6f72ea62dd060dd6da8c168c6d407d8a8))
* release Rust crate changes ([a234f34](https://github.com/special-place-ai-heaven/terminal-commander/commit/a234f34af39a211509e61214f39858838bd776af))
* release Rust crate changes ([b1bf11f](https://github.com/special-place-ai-heaven/terminal-commander/commit/b1bf11f6bd5c0262df0ce704bafda8105cf0f35c))


### Bug Fixes

* **tests:** unique per-process TC_SESSION tokens; probe retries pipe instance-gap; npm WSL env leak; honest cargo.warning labels (S6,S7,S9) ([fb56f26](https://github.com/special-place-ai-heaven/terminal-commander/commit/fb56f267b4349af2ee57709ff31b8f5e25c1a7fb))

## [0.1.47](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.46...v0.1.47) (2026-06-09)


### Features

* release Rust crate changes ([3e652cf](https://github.com/special-place-ai-heaven/terminal-commander/commit/3e652cf575e97ac74d86e07dc41bf24e1a731fe5))
* release Rust crate changes ([c1581b9](https://github.com/special-place-ai-heaven/terminal-commander/commit/c1581b9a030611a191af0d82c7afe63b891715de))

## [0.1.46](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.45...v0.1.46) (2026-06-04)


### Bug Fixes

* release Rust crate changes ([9cd97ce](https://github.com/special-place-ai-heaven/terminal-commander/commit/9cd97cec079dda2d7f90628d54817727b3fae61d))
* **windows:** user-space AV-safety — behave like a developer, not a vendor ([#91](https://github.com/special-place-ai-heaven/terminal-commander/issues/91)) ([98826e6](https://github.com/special-place-ai-heaven/terminal-commander/commit/98826e648a1cc2b307deb30f76d72f4e55954029))

## [0.1.45](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.44...v0.1.45) (2026-06-04)


### Bug Fixes

* release Rust crate changes ([b06a9bd](https://github.com/special-place-ai-heaven/terminal-commander/commit/b06a9bdf9f144874492f2d6b6d7d72dcf9994072))

## [0.1.44](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.43...v0.1.44) (2026-06-03)


### Bug Fixes

* clear deferred correctness/security/trust backlog (12 findings + CI footgun + polish) ([#86](https://github.com/special-place-ai-heaven/terminal-commander/issues/86)) ([272e644](https://github.com/special-place-ai-heaven/terminal-commander/commit/272e6448094414ac184cff3068be86ccc903c0f2))
* release Rust crate changes ([1554449](https://github.com/special-place-ai-heaven/terminal-commander/commit/15544496b8b9e2665c72799e7c547e2a8c94399b))

## [0.1.43](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.42...v0.1.43) (2026-06-03)


### Features

* release Rust crate changes ([8e758d9](https://github.com/special-place-ai-heaven/terminal-commander/commit/8e758d9063c9c14cbbb1b91753dfa5cb957777dc))
* Subscriptions Phase 2 + Phase 3 (stream bridge, notifications, tags, seek, fairness) ([#83](https://github.com/special-place-ai-heaven/terminal-commander/issues/83)) ([c9c07bf](https://github.com/special-place-ai-heaven/terminal-commander/commit/c9c07bfbabe1866ef0e661840dcdf86f2da35a23))

## [0.1.42](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.41...v0.1.42) (2026-06-03)


### Features

* release Rust crate changes ([e4a3f48](https://github.com/special-place-ai-heaven/terminal-commander/commit/e4a3f48f720d23b5077997fb0a1f16e4537c6172))

## [0.1.41](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.40...v0.1.41) (2026-06-02)


### Bug Fixes

* release Rust crate changes ([28b0d51](https://github.com/special-place-ai-heaven/terminal-commander/commit/28b0d510752a84370b3b5958ed79b7590f682781))
* round-1 trust/security hardening from external code review ([#77](https://github.com/special-place-ai-heaven/terminal-commander/issues/77)) ([f4e891d](https://github.com/special-place-ai-heaven/terminal-commander/commit/f4e891dc743ce8600c7312546a0c1def420a45a7))

## [0.1.40](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.39...v0.1.40) (2026-06-02)


### Bug Fixes

* release Rust crate changes ([2c02ebc](https://github.com/special-place-ai-heaven/terminal-commander/commit/2c02ebcedecf014f6481c64dc7e3cf66fbfebcb1))

## [0.1.39](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.38...v0.1.39) (2026-06-02)


### Bug Fixes

* release Rust crate changes ([bb183c8](https://github.com/special-place-ai-heaven/terminal-commander/commit/bb183c8783191f60de6aa97a544d823145a61844))

## [0.1.38](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.37...v0.1.38) (2026-06-01)


### Features

* release Rust crate changes ([90a417d](https://github.com/special-place-ai-heaven/terminal-commander/commit/90a417dac37d626a3b09f266f623a6bbdd1ba9cb))

## [0.1.37](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.36...v0.1.37) (2026-06-01)


### Features

* release Rust crate changes ([211bc09](https://github.com/special-place-ai-heaven/terminal-commander/commit/211bc09cafba9e583ee55cd3592a2a882112def2))
* release Rust crate changes ([2033188](https://github.com/special-place-ai-heaven/terminal-commander/commit/2033188234ff938004806caced2ed50b1927ec6a))
* release Rust crate changes ([e2b40ae](https://github.com/special-place-ai-heaven/terminal-commander/commit/e2b40aeab79712cdff96fce6bf546cda6ecb5f70))
* release Rust crate changes ([ffb82ea](https://github.com/special-place-ai-heaven/terminal-commander/commit/ffb82ea740acc92e4f52f5622f83bebec7ebfc7d))
* release Rust crate changes ([fc022b7](https://github.com/special-place-ai-heaven/terminal-commander/commit/fc022b7421962147aed14cbb12bc1f71da6dd294))
* release Rust crate changes ([fdaa615](https://github.com/special-place-ai-heaven/terminal-commander/commit/fdaa615ee9ec56718fec3ebb5505ea44e2f44508))
* release Rust crate changes ([b3e5a9f](https://github.com/special-place-ai-heaven/terminal-commander/commit/b3e5a9f00d0f25d0cc7b1558f42b4ebcefc0fb76))
* release Rust crate changes ([22ec50a](https://github.com/special-place-ai-heaven/terminal-commander/commit/22ec50a521788831f34e8b33b1b5a17fe5ca7d52))


### Bug Fixes

* correctness & trust hardening across the workspace (audits 2026-05-29 + 2026-06-01) ([#68](https://github.com/special-place-ai-heaven/terminal-commander/issues/68)) ([7d839ed](https://github.com/special-place-ai-heaven/terminal-commander/commit/7d839edb022aa38093913f83c81809c9caff281d))

## [0.1.36](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.35...v0.1.36) (2026-05-28)


### Features

* **bootstrap:** zero-touch npm install with lazy MCP repair ([b7b2e9f](https://github.com/special-place-ai-heaven/terminal-commander/commit/b7b2e9fb093274dfe8d6f6a9205b1dd13a6736e1))
* **cli:** add `restart` verb that forces a daemon replace (F3) ([54d70f7](https://github.com/special-place-ai-heaven/terminal-commander/commit/54d70f7d6d3b138a5d7308aee1667ae50b659aca))
* **cli:** npm postinstall daemon-replace (best-effort) ([aee8f94](https://github.com/special-place-ai-heaven/terminal-commander/commit/aee8f94de76d69033d0132a5324fe58cf03ee8c7))
* **daemon:** autostart on WSL boot and before MCP bridge ([499c093](https://github.com/special-place-ai-heaven/terminal-commander/commit/499c093ccdb72b8a23f01b305f430946213042de))
* **harness:** mint and export per-harness TC_SESSION (F1 wiring phase 1) ([ee8614f](https://github.com/special-place-ai-heaven/terminal-commander/commit/ee8614feeaf8b5d540d11eaee18539f31c813e41))
* **harness:** mirror 'default' token reservation in JS validator ([6a6ee9f](https://github.com/special-place-ai-heaven/terminal-commander/commit/6a6ee9fac8790fcc178f81f1540b76510a2827bd))
* **install:** zero-touch Windows bootstrap and harness auto-config ([4eba830](https://github.com/special-place-ai-heaven/terminal-commander/commit/4eba83014c2c4faf25f42705d1b3ba92de34e5d4))
* release Rust crate changes ([dc66969](https://github.com/special-place-ai-heaven/terminal-commander/commit/dc669696c4c09e54c5af312e6448ac489f97143e))
* release Rust crate changes ([efdb79d](https://github.com/special-place-ai-heaven/terminal-commander/commit/efdb79d01370a4b651d25efedb576aa51f12dcdb))
* release Rust crate changes ([6178805](https://github.com/special-place-ai-heaven/terminal-commander/commit/617880510dcd8a3b2b64e9759695341d1be3b0c0))
* release Rust crate changes ([c092260](https://github.com/special-place-ai-heaven/terminal-commander/commit/c09226055ba06dfdf85e29f2f71843923ecf7879))
* release Rust crate changes ([3d913e7](https://github.com/special-place-ai-heaven/terminal-commander/commit/3d913e7019fbe2e0224fec98a006a81e92f1a179))
* release Rust crate changes ([6575cf3](https://github.com/special-place-ai-heaven/terminal-commander/commit/6575cf318730ffa6327fe8d02a86ab909e1022db))
* release Rust crate changes ([59d6753](https://github.com/special-place-ai-heaven/terminal-commander/commit/59d6753baa99a9cbdb72cf3d66a7e8da094684e8))
* **release:** prepare first npm beta publish ([ab4b87e](https://github.com/special-place-ai-heaven/terminal-commander/commit/ab4b87ee952f208391f101cf8cc1f536f0df6106))
* **resolver:** support darwin/x64 + darwin/arm64 platform targets ([44eadd6](https://github.com/special-place-ai-heaven/terminal-commander/commit/44eadd6be09de599efe2c1b32a32efa0fb774634))
* **wsl:** forward TC_SESSION across the WSL bridge via WSLENV (F1 phase 2) ([f5da5c4](https://github.com/special-place-ai-heaven/terminal-commander/commit/f5da5c4cdc2a2758fe21b5ba792b8decbcb1424b))
* **wsl:** rebuild WSLENV from TC-only allowlist (drop ambient; closes WSL_SUDO_CREDENTIAL leak) ([802982c](https://github.com/special-place-ai-heaven/terminal-commander/commit/802982c5ed7322fccf34e0b10fbb57dc9951492e))


### Bug Fixes

* address two-reviewer code-review findings (codex + senior reviewer) ([a46629f](https://github.com/special-place-ai-heaven/terminal-commander/commit/a46629ffc97f944c5b890521a7172b2192aa501d))
* advertise command_output_tail in discovery + route restart through bin shim (review) ([6279bf3](https://github.com/special-place-ai-heaven/terminal-commander/commit/6279bf3393063c39d300c062e696ef516b5071b9))
* **cli:** drop postinstall daemon-replace (violated av-safe passive-install invariant) ([58c28d2](https://github.com/special-place-ai-heaven/terminal-commander/commit/58c28d2aa0f336c038869ce62cca4e8fc19970c8))
* **cursor:** generate portable MCP command, no leaked \Users path ([9c8392c](https://github.com/special-place-ai-heaven/terminal-commander/commit/9c8392c7e36580849f80e588abcb2ee7be1c31a2))
* make npm distribution av-safe ([af24679](https://github.com/special-place-ai-heaven/terminal-commander/commit/af246791160b0b84fbf0a2501fb9c780e044d83b))
* make terminal commander setup and update native-first ([35f0ac9](https://github.com/special-place-ai-heaven/terminal-commander/commit/35f0ac9a372a00b5b7a7d1cb1941660791485da0))
* **mcp+supervisor.js:** close 3 codex follow-up issues from ae2de3c ([d64bb88](https://github.com/special-place-ai-heaven/terminal-commander/commit/d64bb883f140401fc296caa7d27c4108e55d91b0))
* **packages:** pin windows-x64 + mac-x64 + mac-arm64 optionalDependencies by version ([25860e3](https://github.com/special-place-ai-heaven/terminal-commander/commit/25860e34a795e52edaada43eb2be95e0bfb394fe))
* release Rust crate changes ([9bfd092](https://github.com/special-place-ai-heaven/terminal-commander/commit/9bfd0929047e62b36df5b4abb4544921880c0916))
* release Rust crate changes ([501448b](https://github.com/special-place-ai-heaven/terminal-commander/commit/501448bf69580897ebebe19f28a9985a3e47308a))
* release Rust crate changes ([dfe73ad](https://github.com/special-place-ai-heaven/terminal-commander/commit/dfe73adef84e3b9e2236725108f2070a04c0cedc))
* release Rust crate changes ([af26888](https://github.com/special-place-ai-heaven/terminal-commander/commit/af268880185b1c1bb18efdb78ec144c4102375e8))
* release Rust crate changes ([949c322](https://github.com/special-place-ai-heaven/terminal-commander/commit/949c322779f59404fc724bb79cce6b73c10b03b6))
* release Rust crate changes ([4665ac2](https://github.com/special-place-ai-heaven/terminal-commander/commit/4665ac2ca6ba303af82a1e70d6a781adcf2386c4))
* release Rust crate changes ([98a45b7](https://github.com/special-place-ai-heaven/terminal-commander/commit/98a45b7058fa25525a9c25e3365aac70e891c44a))
* release Rust crate changes ([74ba620](https://github.com/special-place-ai-heaven/terminal-commander/commit/74ba620ae82accfc5243b9cb76e4165a5f9bc440))
* release Rust crate changes ([371f33b](https://github.com/special-place-ai-heaven/terminal-commander/commit/371f33bbc1ec2a649d72f945ec8449aac359795c))
* release Rust crate changes ([0b22480](https://github.com/special-place-ai-heaven/terminal-commander/commit/0b224802733f03c4398f4f73bbcd01aff729dfeb))
* release Rust crate changes ([fdf60a3](https://github.com/special-place-ai-heaven/terminal-commander/commit/fdf60a3bcc83a9b807eb2ccde31174fb304ae27b))
* release Rust crate changes ([2d69a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/2d69a83ea6319082fc4678d91abb842c130e0b2a))
* release Rust crate changes ([55e5ae8](https://github.com/special-place-ai-heaven/terminal-commander/commit/55e5ae8194aed4d8e5f6b174d93075602b77af51))
* **setup:** honor --print-config as no-write in harness bootstrap ([c24ab7a](https://github.com/special-place-ai-heaven/terminal-commander/commit/c24ab7af85072043cada3d35605159010bf05936))
* **supervisor.js:** await daemon readiness before spawning MCP (cold-start race) ([f436f48](https://github.com/special-place-ai-heaven/terminal-commander/commit/f436f48ae5a57c609303c24ecec452c0692081f3))
* **supervisor.js:** close parent fd copy after daemon spawn ([1c29109](https://github.com/special-place-ai-heaven/terminal-commander/commit/1c29109d67a397bed2c3d036a67650121b160474))
* **supervisor.js:** early-return on signal during cold-start wait ([62ce224](https://github.com/special-place-ai-heaven/terminal-commander/commit/62ce224237379de70e736005a3e76a55d62defd0))
* **supervisor.js:** stop deleting session state on MCP exit ([56fb0cb](https://github.com/special-place-ai-heaven/terminal-commander/commit/56fb0cb27de0ebe6ed1ac6eb13feced8f4eb44dc))
* tighten error/diagnostic correctness (M4 M5 M6 M7) ([fc0d38a](https://github.com/special-place-ai-heaven/terminal-commander/commit/fc0d38a19ef0530dc678c48bfac038cd45cd009a))
* **update:** widen preflight scope to the whole npm package dir ([984fcb3](https://github.com/special-place-ai-heaven/terminal-commander/commit/984fcb303f2106c049fbf945783f3f4c0018cb6b))
* **windows:** reliable WSL MCP bridge and harness config paths ([13cae8e](https://github.com/special-place-ai-heaven/terminal-commander/commit/13cae8e194eedae06f26f21c798cc298dbd57fbf))

## [0.1.35](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.34...v0.1.35) (2026-05-28)


### Features

* release Rust crate changes ([dc66969](https://github.com/special-place-ai-heaven/terminal-commander/commit/dc669696c4c09e54c5af312e6448ac489f97143e))

## [0.1.34](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.33...v0.1.34) (2026-05-28)


### Bug Fixes

* release Rust crate changes ([9bfd092](https://github.com/special-place-ai-heaven/terminal-commander/commit/9bfd0929047e62b36df5b4abb4544921880c0916))

## [0.1.33](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.32...v0.1.33) (2026-05-28)


### Bug Fixes

* release Rust crate changes ([501448b](https://github.com/special-place-ai-heaven/terminal-commander/commit/501448bf69580897ebebe19f28a9985a3e47308a))

## [0.1.32](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.31...v0.1.32) (2026-05-28)


### Bug Fixes

* release Rust crate changes ([dfe73ad](https://github.com/special-place-ai-heaven/terminal-commander/commit/dfe73adef84e3b9e2236725108f2070a04c0cedc))

## [0.1.31](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.30...v0.1.31) (2026-05-28)


### Features

* release Rust crate changes ([efdb79d](https://github.com/special-place-ai-heaven/terminal-commander/commit/efdb79d01370a4b651d25efedb576aa51f12dcdb))

## [0.1.30](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.29...v0.1.30) (2026-05-28)


### Bug Fixes

* release Rust crate changes ([af26888](https://github.com/special-place-ai-heaven/terminal-commander/commit/af268880185b1c1bb18efdb78ec144c4102375e8))

## [0.1.29](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.28...v0.1.29) (2026-05-28)


### Bug Fixes

* release Rust crate changes ([949c322](https://github.com/special-place-ai-heaven/terminal-commander/commit/949c322779f59404fc724bb79cce6b73c10b03b6))

## [0.1.28](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.27...v0.1.28) (2026-05-28)


### Bug Fixes

* release Rust crate changes ([4665ac2](https://github.com/special-place-ai-heaven/terminal-commander/commit/4665ac2ca6ba303af82a1e70d6a781adcf2386c4))
* **update:** widen preflight scope to the whole npm package dir ([984fcb3](https://github.com/special-place-ai-heaven/terminal-commander/commit/984fcb303f2106c049fbf945783f3f4c0018cb6b))

## [0.1.27](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.26...v0.1.27) (2026-05-28)


### Bug Fixes

* release Rust crate changes ([98a45b7](https://github.com/special-place-ai-heaven/terminal-commander/commit/98a45b7058fa25525a9c25e3365aac70e891c44a))

## [0.1.26](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.25...v0.1.26) (2026-05-28)


### Features

* **harness:** mint and export per-harness TC_SESSION (F1 wiring phase 1) ([ee8614f](https://github.com/special-place-ai-heaven/terminal-commander/commit/ee8614feeaf8b5d540d11eaee18539f31c813e41))
* **harness:** mirror 'default' token reservation in JS validator ([6a6ee9f](https://github.com/special-place-ai-heaven/terminal-commander/commit/6a6ee9fac8790fcc178f81f1540b76510a2827bd))
* release Rust crate changes ([6178805](https://github.com/special-place-ai-heaven/terminal-commander/commit/617880510dcd8a3b2b64e9759695341d1be3b0c0))
* **wsl:** forward TC_SESSION across the WSL bridge via WSLENV (F1 phase 2) ([f5da5c4](https://github.com/special-place-ai-heaven/terminal-commander/commit/f5da5c4cdc2a2758fe21b5ba792b8decbcb1424b))
* **wsl:** rebuild WSLENV from TC-only allowlist (drop ambient; closes WSL_SUDO_CREDENTIAL leak) ([802982c](https://github.com/special-place-ai-heaven/terminal-commander/commit/802982c5ed7322fccf34e0b10fbb57dc9951492e))


### Bug Fixes

* address two-reviewer code-review findings (codex + senior reviewer) ([a46629f](https://github.com/special-place-ai-heaven/terminal-commander/commit/a46629ffc97f944c5b890521a7172b2192aa501d))
* tighten error/diagnostic correctness (M4 M5 M6 M7) ([fc0d38a](https://github.com/special-place-ai-heaven/terminal-commander/commit/fc0d38a19ef0530dc678c48bfac038cd45cd009a))

## [0.1.25](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.24...v0.1.25) (2026-05-27)


### Features

* release Rust crate changes ([c092260](https://github.com/special-place-ai-heaven/terminal-commander/commit/c09226055ba06dfdf85e29f2f71843923ecf7879))

## [0.1.24](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.23...v0.1.24) (2026-05-27)


### Bug Fixes

* release Rust crate changes ([74ba620](https://github.com/special-place-ai-heaven/terminal-commander/commit/74ba620ae82accfc5243b9cb76e4165a5f9bc440))

## [0.1.23](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.22...v0.1.23) (2026-05-27)


### Bug Fixes

* release Rust crate changes ([371f33b](https://github.com/special-place-ai-heaven/terminal-commander/commit/371f33bbc1ec2a649d72f945ec8449aac359795c))

## [0.1.22](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.21...v0.1.22) (2026-05-27)


### Bug Fixes

* release Rust crate changes ([0b22480](https://github.com/special-place-ai-heaven/terminal-commander/commit/0b224802733f03c4398f4f73bbcd01aff729dfeb))

## [0.1.21](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.20...v0.1.21) (2026-05-27)


### Bug Fixes

* release Rust crate changes ([fdf60a3](https://github.com/special-place-ai-heaven/terminal-commander/commit/fdf60a3bcc83a9b807eb2ccde31174fb304ae27b))

## [0.1.20](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.19...v0.1.20) (2026-05-27)


### Bug Fixes

* advertise command_output_tail in discovery + route restart through bin shim (review) ([6279bf3](https://github.com/special-place-ai-heaven/terminal-commander/commit/6279bf3393063c39d300c062e696ef516b5071b9))
* release Rust crate changes ([2d69a83](https://github.com/special-place-ai-heaven/terminal-commander/commit/2d69a83ea6319082fc4678d91abb842c130e0b2a))

## [0.1.19](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.18...v0.1.19) (2026-05-27)


### Features

* **cli:** add `restart` verb that forces a daemon replace (F3) ([54d70f7](https://github.com/special-place-ai-heaven/terminal-commander/commit/54d70f7d6d3b138a5d7308aee1667ae50b659aca))
* release Rust crate changes ([3d913e7](https://github.com/special-place-ai-heaven/terminal-commander/commit/3d913e7019fbe2e0224fec98a006a81e92f1a179))

## [0.1.18](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.17...v0.1.18) (2026-05-27)


### Bug Fixes

* release Rust crate changes ([55e5ae8](https://github.com/special-place-ai-heaven/terminal-commander/commit/55e5ae8194aed4d8e5f6b174d93075602b77af51))

## [0.1.17](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.16...v0.1.17) (2026-05-27)


### Bug Fixes

* **cursor:** generate portable MCP command, no leaked \Users path ([9c8392c](https://github.com/special-place-ai-heaven/terminal-commander/commit/9c8392c7e36580849f80e588abcb2ee7be1c31a2))

## [0.1.16](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.15...v0.1.16) (2026-05-27)


### Bug Fixes

* **cli:** drop postinstall daemon-replace (violated av-safe passive-install invariant) ([58c28d2](https://github.com/special-place-ai-heaven/terminal-commander/commit/58c28d2aa0f336c038869ce62cca4e8fc19970c8))

## [0.1.15](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.14...v0.1.15) (2026-05-27)


### Features

* **cli:** npm postinstall daemon-replace (best-effort) ([aee8f94](https://github.com/special-place-ai-heaven/terminal-commander/commit/aee8f94de76d69033d0132a5324fe58cf03ee8c7))
* release Rust crate changes ([6575cf3](https://github.com/special-place-ai-heaven/terminal-commander/commit/6575cf318730ffa6327fe8d02a86ab909e1022db))

## [0.1.14](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.13...v0.1.14) (2026-05-27)


### Features

* release Rust crate changes ([59d6753](https://github.com/special-place-ai-heaven/terminal-commander/commit/59d6753baa99a9cbdb72cf3d66a7e8da094684e8))

## [0.1.13](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.12...v0.1.13) (2026-05-26)


### Features

* **bootstrap:** zero-touch npm install with lazy MCP repair ([b7b2e9f](https://github.com/special-place-ai-heaven/terminal-commander/commit/b7b2e9fb093274dfe8d6f6a9205b1dd13a6736e1))
* **daemon:** autostart on WSL boot and before MCP bridge ([499c093](https://github.com/special-place-ai-heaven/terminal-commander/commit/499c093ccdb72b8a23f01b305f430946213042de))
* **install:** zero-touch Windows bootstrap and harness auto-config ([4eba830](https://github.com/special-place-ai-heaven/terminal-commander/commit/4eba83014c2c4faf25f42705d1b3ba92de34e5d4))
* **release:** prepare first npm beta publish ([ab4b87e](https://github.com/special-place-ai-heaven/terminal-commander/commit/ab4b87ee952f208391f101cf8cc1f536f0df6106))
* **resolver:** support darwin/x64 + darwin/arm64 platform targets ([44eadd6](https://github.com/special-place-ai-heaven/terminal-commander/commit/44eadd6be09de599efe2c1b32a32efa0fb774634))


### Bug Fixes

* make npm distribution av-safe ([af24679](https://github.com/special-place-ai-heaven/terminal-commander/commit/af246791160b0b84fbf0a2501fb9c780e044d83b))
* make terminal commander setup and update native-first ([35f0ac9](https://github.com/special-place-ai-heaven/terminal-commander/commit/35f0ac9a372a00b5b7a7d1cb1941660791485da0))
* **mcp+supervisor.js:** close 3 codex follow-up issues from ae2de3c ([d64bb88](https://github.com/special-place-ai-heaven/terminal-commander/commit/d64bb883f140401fc296caa7d27c4108e55d91b0))
* **packages:** pin windows-x64 + mac-x64 + mac-arm64 optionalDependencies by version ([25860e3](https://github.com/special-place-ai-heaven/terminal-commander/commit/25860e34a795e52edaada43eb2be95e0bfb394fe))
* **setup:** honor --print-config as no-write in harness bootstrap ([c24ab7a](https://github.com/special-place-ai-heaven/terminal-commander/commit/c24ab7af85072043cada3d35605159010bf05936))
* **supervisor.js:** await daemon readiness before spawning MCP (cold-start race) ([f436f48](https://github.com/special-place-ai-heaven/terminal-commander/commit/f436f48ae5a57c609303c24ecec452c0692081f3))
* **supervisor.js:** close parent fd copy after daemon spawn ([1c29109](https://github.com/special-place-ai-heaven/terminal-commander/commit/1c29109d67a397bed2c3d036a67650121b160474))
* **supervisor.js:** early-return on signal during cold-start wait ([62ce224](https://github.com/special-place-ai-heaven/terminal-commander/commit/62ce224237379de70e736005a3e76a55d62defd0))
* **supervisor.js:** stop deleting session state on MCP exit ([56fb0cb](https://github.com/special-place-ai-heaven/terminal-commander/commit/56fb0cb27de0ebe6ed1ac6eb13feced8f4eb44dc))
* **windows:** reliable WSL MCP bridge and harness config paths ([13cae8e](https://github.com/special-place-ai-heaven/terminal-commander/commit/13cae8e194eedae06f26f21c798cc298dbd57fbf))

## [0.1.11](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.10...v0.1.11) (2026-05-26)


### Bug Fixes

* **setup:** honor --print-config as no-write in harness bootstrap ([c24ab7a](https://github.com/special-place-ai-heaven/terminal-commander/commit/c24ab7af85072043cada3d35605159010bf05936))

## [0.1.10](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.9...v0.1.10) (2026-05-25)


### Bug Fixes

* make terminal commander setup and update native-first ([35f0ac9](https://github.com/special-place-ai-heaven/terminal-commander/commit/35f0ac9a372a00b5b7a7d1cb1941660791485da0))

## [0.1.9](https://github.com/special-place-ai-heaven/terminal-commander/compare/v0.1.8...v0.1.9) (2026-05-25)


### Bug Fixes

* make npm distribution av-safe ([af24679](https://github.com/special-place-ai-heaven/terminal-commander/commit/af246791160b0b84fbf0a2501fb9c780e044d83b))

## [0.1.8](https://github.com/special-place-administrator/terminal-commander/compare/v0.1.7...v0.1.8) (2026-05-25)


### Features

* **bootstrap:** zero-touch npm install with lazy MCP repair ([b7b2e9f](https://github.com/special-place-administrator/terminal-commander/commit/b7b2e9fb093274dfe8d6f6a9205b1dd13a6736e1))
* **daemon:** autostart on WSL boot and before MCP bridge ([499c093](https://github.com/special-place-administrator/terminal-commander/commit/499c093ccdb72b8a23f01b305f430946213042de))
* **install:** zero-touch Windows bootstrap and harness auto-config ([4eba830](https://github.com/special-place-administrator/terminal-commander/commit/4eba83014c2c4faf25f42705d1b3ba92de34e5d4))
* **release:** prepare first npm beta publish ([ab4b87e](https://github.com/special-place-administrator/terminal-commander/commit/ab4b87ee952f208391f101cf8cc1f536f0df6106))
* **resolver:** support darwin/x64 + darwin/arm64 platform targets ([44eadd6](https://github.com/special-place-administrator/terminal-commander/commit/44eadd6be09de599efe2c1b32a32efa0fb774634))


### Bug Fixes

* **mcp+supervisor.js:** close 3 codex follow-up issues from ae2de3c ([d64bb88](https://github.com/special-place-administrator/terminal-commander/commit/d64bb883f140401fc296caa7d27c4108e55d91b0))
* **packages:** pin windows-x64 + mac-x64 + mac-arm64 optionalDependencies by version ([25860e3](https://github.com/special-place-administrator/terminal-commander/commit/25860e34a795e52edaada43eb2be95e0bfb394fe))
* **supervisor.js:** await daemon readiness before spawning MCP (cold-start race) ([f436f48](https://github.com/special-place-administrator/terminal-commander/commit/f436f48ae5a57c609303c24ecec452c0692081f3))
* **supervisor.js:** close parent fd copy after daemon spawn ([1c29109](https://github.com/special-place-administrator/terminal-commander/commit/1c29109d67a397bed2c3d036a67650121b160474))
* **supervisor.js:** early-return on signal during cold-start wait ([62ce224](https://github.com/special-place-administrator/terminal-commander/commit/62ce224237379de70e736005a3e76a55d62defd0))
* **supervisor.js:** stop deleting session state on MCP exit ([56fb0cb](https://github.com/special-place-administrator/terminal-commander/commit/56fb0cb27de0ebe6ed1ac6eb13feced8f4eb44dc))
* **windows:** reliable WSL MCP bridge and harness config paths ([13cae8e](https://github.com/special-place-administrator/terminal-commander/commit/13cae8e194eedae06f26f21c798cc298dbd57fbf))

## [0.1.5](https://github.com/special-place-administrator/terminal-commander/compare/v0.1.4...v0.1.5) (2026-05-25)


### Features

* **resolver:** support darwin/x64 + darwin/arm64 platform targets ([44eadd6](https://github.com/special-place-administrator/terminal-commander/commit/44eadd6be09de599efe2c1b32a32efa0fb774634))


### Bug Fixes

* **packages:** pin windows-x64 + mac-x64 + mac-arm64 optionalDependencies by version ([25860e3](https://github.com/special-place-administrator/terminal-commander/commit/25860e34a795e52edaada43eb2be95e0bfb394fe))

## [0.1.4](https://github.com/special-place-administrator/terminal-commander/compare/v0.1.3...v0.1.4) (2026-05-23)


### Features

* **bootstrap:** zero-touch npm install with lazy MCP repair on first connect ([b7b2e9f](https://github.com/special-place-administrator/terminal-commander/commit/b7b2e9fb093274dfe8d6f6a9205b1dd13a6736e1))
* **daemon:** autostart on WSL boot (systemd or profile) and before MCP bridge ([499c093](https://github.com/special-place-administrator/terminal-commander/commit/499c093ccdb72b8a23f01b305f430946213042de))


### Bug Fixes

* **windows:** WSL MCP bridge uses Linux-first PATH and re-execs native MCP when the Windows npm shim is invoked under /mnt/c ([13cae8e](https://github.com/special-place-administrator/terminal-commander/commit/13cae8e194eedae06f26f21c798cc298dbd57fbf))
* **harness:** Claude Code MCP writes target ~/.claude.json ([13cae8e](https://github.com/special-place-administrator/terminal-commander/commit/13cae8e194eedae06f26f21c798cc298dbd57fbf))

## [0.1.3](https://github.com/special-place-administrator/terminal-commander/compare/v0.1.2...v0.1.3) (2026-05-23)


### Features

* **install:** zero-touch Windows bootstrap and harness auto-config ([4eba830](https://github.com/special-place-administrator/terminal-commander/commit/4eba83014c2c4faf25f42705d1b3ba92de34e5d4))
* **release:** prepare first npm beta publish ([ab4b87e](https://github.com/special-place-administrator/terminal-commander/commit/ab4b87ee952f208391f101cf8cc1f536f0df6106))

## [0.1.2](https://github.com/special-place-administrator/terminal-commander/compare/v0.1.1...v0.1.2) (2026-05-23)


### Features

* **install:** zero-touch Windows bootstrap and harness auto-config ([4eba830](https://github.com/special-place-administrator/terminal-commander/commit/4eba83014c2c4faf25f42705d1b3ba92de34e5d4))
* **release:** prepare first npm beta publish ([ab4b87e](https://github.com/special-place-administrator/terminal-commander/commit/ab4b87ee952f208391f101cf8cc1f536f0df6106))

## [0.1.1-beta.1](https://github.com/special-place-administrator/terminal-commander/compare/v0.1.0-beta.1...v0.1.1-beta.1) (2026-05-23)


### Features

* **release:** prepare first npm beta publish ([ab4b87e](https://github.com/special-place-administrator/terminal-commander/commit/ab4b87ee952f208391f101cf8cc1f536f0df6106))
