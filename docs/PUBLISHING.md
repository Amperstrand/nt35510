# Publishing to crates.io

The crate is `nt35510`, owned on crates.io by the `Amperstrand` login; its
versions are permanent once published. This page is the whole procedure.

## Once: link the trusted publisher

Trusted publishing means no API token is stored anywhere: the `Publish`
workflow proves which repository, workflow file and environment it is, and
crates.io gives it a token that lives thirty minutes.

1. On GitHub, in this repository: **Settings → Environments → New
   environment** → name it `release`. (A required reviewer there is the
   approval step before anything is published; add one if you want a second
   pair of eyes.)
2. On crates.io, logged in as `Amperstrand`: **the crate → Settings →
   Trusted Publishing → add a publisher**: repository `Amperstrand/nt35510`,
   workflow `publish.yml`, environment `release`.

That is all the credentials involved. Nothing else can publish this crate
from this repository unless it is that workflow in that environment.

## Per release

1. **The version is the tag is the content.** On `main`, `Cargo.toml` says
   the version and `CHANGELOG.md` has its section. Merge that.
2. Tag the merge commit, with the version as the tag:
   `git tag -a v0.2.2 -m "nt35510 0.2.2" && git push origin v0.2.2`.
   The gate (`ci.yml`) runs on the tag too, and ends in
   `cargo publish --dry-run`.
3. **The device gate, passed and recorded.** Nothing is published because it
   builds, packages or is green in CI. Before the dispatch, the tag's commit
   has run on the board through **every board support package that pins this
   crate**, with the crate at that commit: each package's own battery where it
   reaches the crate, the examples that do where it does not, and the panel
   photographed; and the result — trees, hashes, what was seen and what was
   not — is recorded on the crate's publish issue. This is the fleet's rule
   for anything published (the handbook, *Where the fleet is going*:
   testing-first); it is a step here because the steps above are mechanical
   and this one is not.

   **Until the gate passes, the tag is provisional.** If the gate changes the
   crate, the fix lands on `main`, the tag moves to the new merge commit, and
   the gate runs again. A tag can be moved until its version is published; a
   published version cannot.
4. **Actions → Publish → Run workflow**, tag `v0.2.2`. The workflow refuses
   a tag that is not the crate's version, packages, verifies, publishes.
5. Read the result on crates.io: the version's page, its docs.rs build, and
   `cargo info nt35510` or `cargo add nt35510@0.2.2 --dry-run` from a
   scratch directory.

## Why 0.2.2 and not 0.2.1

`v0.2.1` (`49a372c`) is the commit the Amperstrand board support packages
pin. Publishing `main` under 0.2.1 would make the published 0.2.1 a
different thing from the tag that already has that name. 0.2.1 is left
unpublished; 0.2.2 is the tag's commit and the commits after it.

## Afterwards

The consumers stop naming a git revision and name the version —
`nt35510 = "0.2.2"` — which is what unblocks `cargo package` in
`embassy-stm32f469i-disco` (its package job is switched off for exactly
this dependency).

## The licence

From 0.2.2 the crate is `MIT OR Apache-2.0`, with both texts in the
repository (`LICENSE-APACHE`, `LICENSE-MIT`); 0.1.0 stays 0BSD
(`LICENSE-0BSD.txt`). A published version's licence cannot be changed
after the fact, which is why this is decided before the first release of
the new line and not after.

## Without trusted publishing

The other way, if the link is not wanted: on crates.io, **Account Settings →
API Tokens**, a token scoped to `publish-update` for this crate with an
expiry; then from a clean checkout of the tag, `cargo publish` with
`CARGO_REGISTRY_TOKEN` set for that one command (`cargo login` would write
it to disk). A token is a secret that outlives the release; prefer the link.
