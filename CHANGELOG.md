# Changelog

All notable changes to Gitadel are recorded here. This project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) and the structure from [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Publish and install private, repository-scoped npm packages with npm and Bun.
  See [NPM-REGISTRY.md](NPM-REGISTRY.md) for registry setup and token scopes.

### Changed

- Generate the REST contract from registered Axum handlers and concrete Rust
  DTOs, with pinned Hey API TypeScript bindings. Frontend builds and production
  packaging now reject contract drift and incompatible frontend types.
- Add offline contract export with `gitadel openapi`, plus `just api-generate`
  and `just api-check`. See API-CONTRACT.md for the workflow and coverage limits.

## [0.24.0] - 2026-11-14

### Added

- Contribution days show commit totals, repositories, contributors, and commit times in hover cards, with a link to the full day.
- File viewers show line numbers and counts, selectable line ranges, commit-pinned sharing links, copying as code or Markdown, search, jump-to-line, per-file history, blame, a declaration outline, and issue creation from selected code. Markdown files offer Source and Preview views; reading preferences are remembered in the browser.
- Repository sidebars support up to ten named website links. `GET` and `PUT /api/v1/repositories/{namespace}/{name}/websites` list and replace them; changes require repository management permission. `gtd repo websites list|set|clear` exposes the same controls, with `set OWNER/REPO 'Demo=https://example.com' 'Docs=https://docs.example.com'` preserving display order.
- `GET …/snippet`, `…/blame`, and `…/symbols` accept `rev` and `path`; snippets and blame also accept inclusive `start` and `end` line numbers. The blob response includes `line_count`, and history accepts `path` to filter commits. `gtd repo file view|snippet|link|blame|symbols|history OWNER/REPO PATH` supports these features, with `--rev`, `--start`, `--end`, and history's `--page` where applicable. Text features support UTF-8 files up to 2 MiB; blame supports up to 20,000 lines. The outline recognizes common function and type declarations rather than providing language-server navigation.
- `GET /api/v1/openapi.json` describes the whole `/api/v1` API as an OpenAPI 3.1 document: every operation with its parameters, authentication, and status codes, and typed request and response schemas for repositories, content, collaborators, branch protection, issues, releases, commit statuses, webhooks, accounts, organizations, namespaces, and deployments. The **API** page in the sidebar renders it, with request examples and a request runner that uses your session. A test fails when a route is added without a description.
- OAuth clients can renew access tokens with the `refresh_token` grant. Token responses carry a `refresh_token` that is valid for a year and single use: each refresh returns a new pair. Revoking an application's authorization also invalidates its refresh tokens.
- Dokploy setup is guided and checked step by step. Connecting Gitadel creates the Dokploy Gitea provider with tokens Gitadel issues itself, so there is no separate authorization in Dokploy, then confirms that Dokploy can list repositories through it. When Dokploy cannot reach the configured address, Gitadel tries its public URL and the addresses its host name resolves to, and keeps the first that works. `POST /api/v1/namespaces/{slug}/integrations/{id}/source/verify` repeats the check.
- A **Deploy** tab on repositories you manage lists their Dokploy deployments with live status, deploy on push, and links into Dokploy, and starts a new setup from a configured connection.
- `gtd deploy setup <repository> --domain <host> --wait` deploys a repository in one command and follows it until the site answers over HTTPS; `gtd deploy status`, `now`, and `suggest` cover the rest. `GET /api/v1/repos/{namespace}/{name}/deploy/suggestions` reports what a repository can deploy before any integration exists.
- Deployment suggestions read Compose files: their services and ports, the service a domain should route to, and warnings about published host ports, `container_name`, bind mounts from the checkout, and Dockerfiles without `EXPOSE`. A Compose deployment's domain routes to the chosen service.
- **Set up deployment** on a repository's Dokploy integration suggests a build from the Dockerfiles and Compose files on the default branch, then creates the project, environment, and resource, sets the Dockerfile build and an optional domain, links the repository, turns on deploy on push, and starts the first deployment in one step. It lists what it did and shows the deployment's progress. A failure undoes what the setup created. The endpoints are `GET …/integrations/{id}/suggestions`, `POST …/integrations/{id}/setup`, and `GET …/integrations/{id}/deployment`.
- **Administration → Storage → Overview** shows every disk Gitadel writes to: its size, what is free, what Gitadel uses and what other files use, with a breakdown into repositories, the database, Git LFS, the container registry, and workflow artifacts, and where each lives. Object storage and PostgreSQL are listed separately because they sit off the host. `GET /api/v1/admin/storage/overview` returns the same figures.

### Changed

- Repository cards place Favorite beneath the icon and provide ZIP and TAR.GZ source downloads alongside clone URLs.
- The left navigation collapse control sits at the top of its sidebar, matching the repository details panel.
- The file viewer keeps its controls in the file's own header row: view mode, find, outline, display settings, and permanent link, with go to line, file history, copying, and the raw file in a menu. Find (Ctrl+F) and go to line (L) open as floating panels, display settings (wrap, font size, tab width) as a popover, and a selection shows its actions in a bar at the bottom of the code. Line ranges can be dragged down the gutter or extended with Shift and the arrow keys, Escape clears a selection, and search marks keep syntax colouring. Blame shows each commit once per run of lines with its age, and long files page inline. Markdown headings link to themselves, and a heading link opens the rendered view instead of the source.
- Repository website links show their host, and an empty list offers **Add a website** to managers. Links can be reordered, addresses without a scheme get `https://`, and problems are explained beside the link before saving.
- The Actions empty state lists the workflows found on the default branch, with any parse errors, when they have not run yet. Without workflows it offers a starter workflow to copy and names the folders it reads, in search order. Repository sidebar controls fit narrow columns, and long descriptions and website names wrap within the panel.
- The administration tabs are grouped into General, People, Storage, Operations, and Activity, with the pages of the open group on a second row, so the bar fits on narrow screens. The open page is underlined on both rows.
- Storage targets moved to their own **Storage targets** tab next to the storage overview.
- The administration pages share one section layout: the same headers, card surfaces, and list frames throughout.

### Fixed

- File editing shows live syntax highlighting, synchronized horizontal scrolling, and a visible caret while preserving native selection and undo.
- Expanding or collapsing folders preserves the open file and its viewer state. JavaScript module files (`.mjs` and `.cjs`) receive JavaScript syntax highlighting.
- Deploy on push to Dokploy works again. Since 0.23.0 push delivery sent the encrypted API key, which Dokploy refused.
- Dokploy setup works with Dokploy 0.30. Gitadel no longer sends `null` for optional fields, which Dokploy rejects, and asking for the `production` environment selects the one every project already has instead of failing.
- Dokploy errors are shown with Dokploy's own message instead of "The request could not be completed".
- A Dokploy Gitea provider configured for another forge can no longer be connected, and one already connected says so instead of failing with "fetch failed". A provider counts as ready only once Dokploy holds a token for it.
- Creating a Dokploy resource checks repository access first and removes the resource again if its source cannot be attached.
- The repository logo picker suggests at most nine images, and only ones with a branding name, README reference, or root or web-asset location.
- Relative links between Markdown files open the linked file again instead of the repository root.
- Connection cards show their full location, such as a storage target's path, instead of cutting it off.

## [0.23.0] - 2026-10-04

A hardening release from a full review of the server and the web interface: a protection bypass, several ways the server could stall or fall over, stored credentials, and a long list of smaller fixes in the API and the interface.

### Security

- Pushes to `HEAD` or to any ref name outside `refs/` are refused. A push to `HEAD` used to be resolved to the default branch without consulting its protection rules, and one-level names such as `packed-refs` were written into the repository directory.
- Requests that rely on the session cookie are refused when the browser reports that they come from another site, including another port or subdomain of the same host. API tokens and requests without `Sec-Fetch-Site` or `Origin` headers are unaffected.
- Integration URLs may not point at the Gitadel host itself (loopback), at link-local addresses such as cloud metadata endpoints, or contain a query, fragment, or credentials. Private networks stay allowed. A Dokploy instance on the same machine must now be addressed by a non-loopback address.
- Markdown can no longer apply the interface's own CSS classes or claim its element ids. Ids in rendered Markdown are prefixed with `user-content-`, and in-page links follow.
- Stalled Git HTTP clients are dropped after two minutes of silence, and at most 64 Git HTTP services run at once; a client can no longer hold every worker thread by opening clones it never finishes.
- Disabling an account takes effect immediately for its open SSH connections and issued LFS tokens.
- Passkeys can only be deleted from a browser session, not with an API token.
- Git, LFS, and API responses no longer reveal whether a private repository exists to callers who cannot read it.
- Actions jobs can no longer publish releases to a repository that was archived or turned into a mirror while they ran.
- Commit emails must be confirmed from an emailed link before commits written with them count on your profile or can author browser commits. An unconfirmed claim no longer blocks the address's real owner, and confirming removes other accounts' unconfirmed claims. Instances without `[smtp]` keep accepting addresses immediately and say so in the interface. Addresses added before this release stay confirmed. `POST /api/v1/me/commit-emails/{email}/verification` resends the link.
- Dokploy API keys, mirror credentials, webhook secrets, OIDC client secrets, and authenticator seeds are stored encrypted under the instance's SSH host key, as Actions secrets already were. Existing values are converted on first start. Replacing the host key makes these unreadable; the interface then names the setting to enter again. Keep the host key in backups, which the built-in backup already does.
- OAuth access tokens expire 30 days after they are issued (`expires_in` in the token response); tokens issued earlier stop working 30 days after the upgrade. There is no refresh grant, so applications run the authorization flow again. **Authorized applications** under Account settings → API tokens lists them and revokes an application's tokens; `GET`/`DELETE /api/v1/me/authorizations[/{client_id}]` do the same.
- Behind a reverse proxy, `server.trusted_proxies` (CIDR list; `GITADEL_TRUSTED_PROXIES`) makes sign-in rate limits, audit events, and SSO and two-factor challenge binding use the client address from `X-Forwarded-For` instead of the proxy's. Forwarded headers from other peers are ignored. The sign-in limiter also keys account lockout on the account and the source, so one source can no longer lock an account for everyone, buckets IPv6 sources by /64, and evicts quiet entries instead of refusing new ones when full.
- Deleting a deploy key, or making it read-only, takes effect on already-open SSH connections.
- A Git client that stops reading its response is disconnected after two minutes instead of holding a service slot for thirty.
- A storage target no longer claims a directory that holds unrelated files.

### Added

- Webhook deliveries that fail with a network error, a timeout, a rate limit, or a server error are retried up to five times, after 1, 5, 15, and 45 minutes. Other 4xx answers and test pings fail at once. Deliveries report `attempts` and `next_attempt_at`.
- `GET .../issues` and `GET .../releases` accept `page` and `per_page` (100 by default and at most) and report the number of matches in `X-Total-Count`. The body is still a plain array. The web interface loads 100 at a time with **Load more**, and `gtd issue list` and `gtd release list` page through the whole list.
- `GET /api/v1/audit` accepts `offset` and `before` (an event id), and the activity log in Administration can load events older than the latest 100.
- Raw files and file views carry an `ETag` and answer a matching `If-None-Match` with `304 Not Modified`.
- A CI workflow type-checks, lints, tests, and builds every push to `main` and every pull request.
- `audit.retention_days` (`GITADEL_AUDIT_RETENTION_DAYS`, default `0` = keep forever) removes older audit events hourly.
- `GET /api/v1/repositories?q=` and the overview endpoint search namespace, name, and description on the server. The command palette, pin editor, and repository list use it once an instance has more than 200 accessible repositories; smaller instances keep instant client-side filtering.

### Changed

- Activity graphs are computed once per change to a repository's branches instead of once per day and per window, and the commits behind a day are cached the same way.
- The commit history page caches each commit's line counts instead of diffing up to 100 commits on every view. History and diff requests are limited to four at a time, and an oversized diff stops rendering at its size limit.
- Issue and release lists load in a fixed number of queries instead of several per row.
- Language statistics are computed once per commit, under the same concurrency limit as the rest of repository analysis.
- Large raw downloads share a 256 MiB memory budget instead of each holding a whole file in memory unbounded.
- Git packs, binary downloads, and archives are no longer compressed a second time in transit.
- Namespace runners ask for work with one scoped query instead of loading every repository and run, and the registry catalog is built with one query.
- Shutdown finishes within 30 seconds: connections and background tasks that have not drained by then are dropped.
- Expired sessions are removed hourly, and audit events are indexed by action.
- An expired session in the web interface sends you to sign-in and back to the page you were on, and a lost connection reads as such instead of "Failed to fetch".
- File, backup, and storage sizes are shown one way everywhere, in binary units with at most one decimal (`1.5 GiB`).
- Issue and release lists in the web interface are cached for up to five minutes, like commit history.
- Hot read paths (repository lists, profiles, issue and release lists, cache lookups) run on a read-only SQLite pool of four connections, so background writes no longer queue in front of page loads. Writes keep the single writer connection.
- A panic in one request no longer terminates the server and every in-flight clone or push (release builds unwind instead of aborting).
- Per-day commit lists and per-commit line statistics have their own cache kinds; the entries written under borrowed kinds are dropped on upgrade and recomputed on demand.

### Fixed

- A transient database error in the mirror, Actions, or integrity scheduler stopped the whole server.
- A mirror synchronization cancelled midway stayed "running" until the server restarted.
- A mirror whose credential or address had become invalid was retried every 30 seconds without ever showing an error. The failure is now recorded and the mirror waits for its next scheduled run.
- Renaming a user who owned integrations, mirror identities, runners, or Actions secrets and variables failed. Profile pins now follow user and organization renames too.
- Namespace runners stopped receiving jobs once an instance had accumulated a long run history.
- Signing in through SSO failed for a new user whose preferred name matched an organization.
- Opening an organization's members, runners, integrations, or mirror credentials page requested the organization list endlessly, and the issue composer did the same for assignable users in a repository without any.
- Signing in returns you to the page that asked for it, including repository pages.
- Copy buttons work when Gitadel is served over plain HTTP.
- The backup page no longer reloads by itself after you leave it, and reports a restore that never starts or never finishes.
- An import in progress keeps updating until it finishes; it used to be polled once.
- SQLite safety settings are applied to every database connection rather than only the first.
- Failed state writes during imports, artifact uploads, and release downloads are logged instead of discarded.
- A release asset upload that failed midway left its partial file in the release directory.

### Removed

- Eighteen unused interface component sets and the five frontend dependencies only they used.

## [0.22.0] - 2026-09-30

### Added

- **Commit emails** in Account settings → Profile. Commits written with one of these addresses count as yours. Your account email counts without being listed, and so do commits carrying a valid signature from one of your SSH keys. An address can belong to one account only, so nobody can claim someone else's commits.
- Choose the name and address that commits made in the browser (file edits and new files) are authored with. They default to your account email, then to the instance placeholder used before.
- `GET`/`PUT /api/v1/me/commit-identity`, `POST /api/v1/me/commit-emails`, and `DELETE /api/v1/me/commit-emails/{email}` manage them.

### Changed

- A person's profile graph now shows their contributions: commits they wrote, in any repository the viewer can read, instead of every commit by anyone in their own namespace. Imported and forked history by other authors no longer fills the graph. Picking a day lists those commits across namespaces. Organization profiles still count every commit in the organization's repositories.
- Commits made in the browser are authored with your commit name and address instead of `username@gitadel.local`, so they count on your profile.

## [0.21.0] - 2026-09-30

### Added

- Edit a file in the browser. **Edit** in a text file's header opens it in an editor with line numbers; Tab and Shift+Tab indent the way the file already does, and Ctrl+S (⌘S) opens the commit dialog. **Commit changes** adds a commit to the branch the file was opened on and shows the new tip. If someone pushed to that branch in the meantime, the commit is refused and the draft is kept, so neither change is lost. Leaving the file, switching branches, or closing the tab asks before discarding unsaved changes. Editing needs write access and a branch (not a tag or commit), and is not offered for binary, LFS, or oversized files, or for mirrors and archived repositories. Branch protection applies as it does to pushes.
- `PUT /api/v1/repositories/{namespace}/{name}/files` replaces an existing file's contents, taking the same body as `POST`. It keeps the file's mode, refuses symlinks and submodules, and refuses a change that leaves the file as it was.
- The details panel on the right of a repository page can be hidden with the button at its top, leaving a slim strip with the button that brings it back and the favorite toggle. The choice is remembered.

## [0.20.0] - 2026-09-30

### Added

- The interface animates. Moving between pages fades the old page out as the new one rises in, while the header and rail stay still. Tab underlines and highlights slide between tabs. Repository views, issue and Actions run pages, file contents, tab panels, dialog steps, and setup wizards settle in as they replace each other. Lists, cards, and settings entries rise in one after another, opened folders unfold, the activity graph fills in column by column, repository sparklines draw themselves, and favoriting or copying confirms with a brief swell. Theme changes cross-fade.
- **Reduce motion** in Account settings → Profile → Appearance turns all of this off on every device. When it is off, Gitadel follows the browser's reduced-motion setting, which also applies on the sign-in pages. With motion reduced, animations and transitions finish at once and the sign-in background holds still; loading spinners keep turning. `PUT /api/v1/me/motion-preference` stores the choice.
- Account settings → Profile gains an Appearance section with the theme choice beside the motion switch.

### Fixed

- The breadcrumb on administration pages named every section "Appearance" except Appearance itself.

## [0.19.0] - 2026-09-30

### Added

- Each day in a profile's activity graph links to a page listing the commits behind it, grouped by repository, with title, author, and time. Each commit opens in its repository. `GET /api/v1/namespaces/{slug}/activity/{date}` serves the list.

### Changed

- **Customize pins** saves each change as you make it, so the dialog no longer has Save and Cancel buttons. Clicking a repository row pins it, and Enter in the search box pins the top match.
- Runners, integrations, and mirror identities for your own namespace moved from a tab bar over your profile into the account menu. Organizations keep their tab bar.
- The theme choice moved from the header into the account menu, which was redesigned. The menu now opens with a link to your profile, and the active theme is shown beside the Theme item.
- Explore no longer shows a heading above the repository list.

### Fixed

- The branch picker above the file tree no longer shrinks to its icon when the column is narrow. The commit age beside it gets cut short first.

## [0.18.0] - 2026-09-29

### Added

- A user or organization page now opens with a profile: the README of the repository named after the namespace (for example `alice/alice`), up to six pinned repositories, and a year of commit activity drawn as a GitHub-style grid. The activity counts commits across the namespace's repositories that you can read, and leaves out mirrors. Owners choose and order the pins with **Customize pins**; the profile steps aside while you search the list.
- `GET /api/v1/namespaces/{slug}/activity` and `GET`/`PUT /api/v1/namespaces/{slug}/pins` serve the activity and pins. Setting pins needs a write token for the namespace owner.

### Fixed

- README badges from `img.shields.io` now render. The Content-Security-Policy allowed only images from the instance itself, so every badge showed as a broken image. `img.shields.io` is the only external image host allowed; other external images stay blocked.

## [0.17.0] - 2026-09-29

### Changed

- The sign-in and registration pages are split in two: an animated panel with the instance mark and tagline on the left, and the form beside it without a card. On narrow screens the panel becomes a banner above the form.
- The animated background is now a soft, misty ravine of faint creases around a dark void, replacing the contour-line canyon.

## [0.16.0] - 2026-09-29

### Changed

- Redesigned the sign-in and registration pages: a centered card over an animated WebGL canyon background, with passkey and single sign-on buttons above the password form and a show/hide password toggle. The background pauses when hidden and stays still with reduced motion.

### Fixed

- Full HTTP clones of repositories with many refs no longer fail with "expected 'packfile'". Gitadel now accepts the gzip-compressed request bodies Git sends for large negotiations.
- Pasting a long SSH public key into the Add an SSH key dialog no longer stretches the form past the dialog; the key wraps inside the field.

## [0.15.0] - 2026-09-29

### Added

- Pushing over HTTP to a repository that does not exist now creates it, as Git over SSH already did. The repository is created in your own namespace or an organization you own, with your default visibility (private unless you changed it), and needs a token with write access.

### Fixed

- Opening a repository with no commits no longer fails with "empty revision spec" and a 500 from the tree and history requests; the empty-repository page shows instead.
- A push or fetch whose upload was cut off partway is now logged as an incomplete request body. It was reported as a "pack checksum mismatch", which hid the interrupted upload.

## [0.14.0] - 2026-09-29

### Added

- Container images get their own storage root, `storage.registry_root` (`/data/registry` in Docker; `--registry-root`, `GITADEL_REGISTRY_ROOT`), like Git LFS. Existing images move out of repository directories automatically on first start.
- The whole container registry can now live on a filesystem or S3-compatible target. Tags and manifest records are stored in the database, and layers and manifests are stored through the active target, so only in-progress uploads need local disk.
- Added one storage administration API for every storage domain: `/api/v1/admin/storage/domains` with status, per-repository usage and filters, migrations, and progress. Administration → Git LFS and → Container registry share one settings page, and `gtd admin storage domain` covers both from the command line.

### Changed

- Git LFS and the container registry share one storage manager, so migration, verification, crash recovery, and cleanup behave the same for both. Every migrated object is read back and SHA-256 verified, and the registry only pauses pushes for the final copy and switch-over.
- Backups include the registry root and metadata. Backups made by 0.13 and earlier still restore and are converted on first start.

### Deprecated

- The `/api/v1/admin/storage/lfs/*`, `/admin/storage/migrations`, `/admin/storage/progress/*`, and `/admin/storage/registry/*` routes and the `gtd admin registry` and LFS storage commands still work but will be removed in a later release. Use the storage domain API and `gtd admin storage domain` instead.

## [0.13.1] - 2026-09-28

### Added

- Added a Windows x86_64 build of `gtd` to GitHub releases.

## [0.13.0] - 2026-09-28

### Added

- Added a one-time setup link for the first administrator. While no account exists, Gitadel prints `/register?setup=…` in its log, so Docker and hosting platforms such as Coolify no longer need an interactive bootstrap command.
- Added prebuilt `gtd` downloads to each GitHub release: statically linked Linux x86_64 and arm64 builds and macOS arm64 and x86_64 builds, with SHA-256 checksums.

### Changed

- `compose.yaml` now pulls the published `ghcr.io/fractal-tess/gitadel` image, so the file works on its own. `compose.actions.yaml` is a standalone stack with the Actions runner and inline configuration, and `compose.build.yaml` builds from a checkout.
- Rewrote the Docker installation guide around the setup link, a settings table, and hosting platforms.

### Fixed

- Gitadel no longer exits when `GITADEL_PUBLIC_URL` is an IP address. Passkeys are disabled with a warning in that case, and passwords and TOTP keep working.

## [0.12.0] - 2026-09-28

### Added

- Added Actions secrets and variables for repositories and namespaces. Secrets are encrypted at rest and cannot be read back; repository values override namespace ones. Manage them under **Settings → Actions** or with `gtd actions secret` and `gtd actions variable`.
- Added `workflow_dispatch` triggers with string, boolean, choice, and number inputs, a **Run workflow** dialog, and `gtd actions run`. Added `schedule` triggers that run on the default branch in UTC and never fire twice across restarts.
- Added `strategy.matrix` with `include`, `exclude`, `fail-fast`, and `max-parallel`. Jobs that need a matrix job wait for all of its combinations.
- Added **Re-run all jobs** and **Re-run failed jobs**, also available as `gtd actions rerun [--failed]`. Each rerun is a new run with an incremented `github.run_attempt`.
- Added `actions.internal_url` for the URLs handed to jobs. The Compose runner overlay sets it, so checkouts and artifacts work without the public URL being reachable from Docker, and the overlay's runner now serves `actions/cache`.
- Added branch and tag protection with exact or glob rules that block force-pushes, deletions, tag moves, or pushes outside an allow list. Rules are enforced over HTTP, SSH, and web commits.
- Added read-only or read-write deploy keys that reach only their repository.
- Added GitHub- and Gitea-compatible commit status APIs for external CI, shown beside commit checks.
- Added webhook subscriptions for `create`, `delete`, `release`, `issues`, `issue_comment`, and `workflow_run` events in addition to `push`.
- Added optional SMTP email with an administrator test page, verified account addresses, password reset from the sign-in page, and notifications for new, assigned, and commented issues and failed Actions runs, with per-user preferences.
- Added TOTP two-factor authentication for password sign-in, with QR enrollment, single-use recovery codes, and an administrator reset.
- Added **Administration → Users** to search, disable, re-enable, and delete accounts. Disabling an account ends its sessions and revokes its tokens. Added pending-invitation revocation and organization deletion.
- Added a **Collaborators** section to personal repository settings.
- Added `gtd` commands for Actions runs and logs, issues and labels, releases and assets, webhooks and deliveries, pull mirrors and mirror identities, repository imports, container registry browsing and storage, protection rules, deploy keys, user and invitation administration, organization deletion, email, and notification preferences.
- Release tags now publish `linux/amd64` and `linux/arm64` images to GHCR and create a GitHub release from this changelog.

### Changed

- Deleting a repository is now immediate and permanent: its Git data, LFS objects, container images, and archive cache are removed, and the confirmation dialog requires typing the repository name. Repositories soft-deleted by earlier releases are removed at startup. The restore and purge endpoints and the `gtd repo restore` and `gtd repo purge` commands are gone; `gtd repo delete` now requires `--confirm OWNER/NAME`.
- The release workflow publishes only to GitHub Container Registry.
- Container builds cache compiled Rust dependencies, so source changes no longer rebuild every crate.

### Fixed

- Fixed `gtd` failing on successful responses without a body, such as webhook redelivery.

## [0.11.0] - 2026-09-27

### Added

- Added a GitHub workflow that builds the container image for every `vX.Y.Z` tag and publishes it to GitHub Container Registry, and to Docker Hub when credentials are configured.
- Added `just publish-image` for publishing a local build to GHCR, a Gitadel registry, and Docker Hub.
- Added a dedicated Git LFS file preview with human-readable object sizes, an exact-byte toggle, a copyable SHA-256 object ID, and the original pointer text.
- Added durable webhook delivery queuing with restart recovery, bounded dispatch, and visible pending state.
- Added bounded source-archive caching and attachment quotas, expiry cleanup, and authenticated deletion.
- Added browser regression coverage for private attachment access, download hardening, and deletion.

### Changed

- Updated every direct Rust dependency to its latest published release, including Comrak 0.55.0 and Russh 0.63.3.
- Standardized frontend and fixture package management on Bun 1.4.2, including Forgejo workflows, and refreshed Nix, container, and JavaScript dependencies to their latest compatible releases.
- Restricted databases, backups, storage roots, archive caches, and generated SSH private keys to their owning account.
- Replaced the unmaintained `serde_yml` and `term_size` dependency paths with maintained or feature-gated upstream alternatives.

### Fixed

- Made the selected repository visibility clearly visible with a contrasting border, including the initial Private selection.
- Hardened authentication state and password work, OIDC callbacks and redirects, administrator bootstrap, webhook egress, uploaded attachments, backups, Actions state transitions, registry tags, browser headers, audit addresses, and affected dependencies following the September security review.
- Git over HTTP now accepts repository URLs without the `.git` suffix, so `actions/checkout` can fetch from Gitadel.
- Fixed the Compose Actions overlay: it pins Forgejo Runner v13.0.0 again, connects the runner and its jobs to Gitadel over the Compose network, and allows commit-pinned actions from code.forgejo.org.
- Corrected the README quick start to create the first administrator with `--bootstrap-admin`.

## [0.10.0] - 2026-09-18

### Added

- Added a **Container registry** tab to every repository, with image names, tags, digest-only references, stored sizes, push timestamps, and copyable Docker pull commands. Empty registries show publishing instructions to repository writers. The browsing API respects repository access and works with local, filesystem, and S3 storage.

### Changed

- Repository search results now show repository logos. Removed the decorative outline around repository logos.
- Repositories without LFS data show **Size** as a plain metric alongside commits, branches, and tags. Repositories with LFS data retain the three-column Git, LFS, and total breakdown.

## [0.9.1] - 2026-09-18

### Changed

- Simplified repository owner choices to names only. New repositories now start with the name focused; Tab moves through description and the large Private/Public buttons. Arrow keys move between visibility choices, Space selects one, and Enter creates the repository.

## [0.9.0] - 2026-09-18

### Added

- Added **Administration → Container registry** with global and per-repository usage, filters, and verified migration between repository-backed local storage and existing filesystem or S3 targets. Registry and Git LFS destinations are selected independently. Backups include external registry payloads and unfinished uploads, and restore them into local storage without requiring the original object store.

### Changed

- Shortened repository visibility choices to **Public** and **Private**.

### Fixed

- Preserved the configured S3 backup provider in listing and lookup when shared storage targets are included in the provider catalog.

## [0.8.0] - 2026-09-18

### Added

- Added a built-in Docker/OCI registry on Gitadel's HTTP origin. Images belong to existing Git repositories and share their visibility, permissions, rename, deletion, and backup lifecycle. The registry supports API-token login, resumable uploads, layer mounts, image indexes, referrers, and content deletion.
- Added repository previews for SVG, PNG, JPEG, WebP, GIF, AVIF, BMP, and ICO files, including repository-scoped LFS images. The viewer supports zoom, actual size, background selection, and SVG source. Rendering runs in a bounded subprocess; SVG downloads remain attachments and cannot load external resources in previews.
- Added repository-wide logo discovery, ranked by branding names, README references, location, and dimensions. General settings now offers detected candidates, automatic selection, manual upload, and an explicit no-icon preference. Selected paths follow later commits and retain their last valid image if removed. Existing repositories are scanned in the background after startup.
- Added in-browser file and tracked-directory creation with branch-tip conflict checks. Creating a directory requires an explicitly named file; existing files are never overwritten.
- Added creation commands, repository imports and migrations, and direct links to specific settings sections in Ctrl+K search.

### Changed

- Empty and tags-only repositories now expose a null default branch. The first branch upload preserves a valid configured branch, otherwise chooses `main`, `master`, `prod`, or `staging`, then the newest committer tip with a lexical tie-break. Initial imports and mirrors prefer the remote's advertised HEAD. Gitadel synchronizes the bare repository's HEAD and preserves the chosen default on later pushes.

## [0.7.1] - 2026-09-17

### Changed

- Docker Compose now starts a standalone Gitadel server with localhost-only published ports. The privileged Actions runner stack is opt-in through `compose.actions.yaml`.
- Container storage and listener defaults now use overridable environment variables, including when running offline backup commands.

### Fixed

- Copied the embedded changelog into the Docker build stage and declared the server's runtime library dependencies. The image builds only the server binary and excludes local configuration, secrets, and runtime data from its build context.

## [0.7.0] - 2026-09-17

### Added

- Added portable CLI login, status, and logout commands. Login validates API tokens before saving a private, server-bound credential file; token-file logins retain runtime references for secret rotation.

### Changed

- The NixOS CLI module now wraps the executable with server and token-file defaults instead of setting session-wide environment variables. SOPS secrets are read at runtime without placing token contents in the Nix store.
- Renamed the remote client executable to `gtd`. Cargo and Nix package/module names remain `gitadel-cli`; existing environment variables and saved credentials are unchanged.

## [0.6.2] - 2026-09-17

### Fixed

- Replaced recursive object traversal in Sley's integrity checker with an explicit work stack. Deep commit histories and nested trees or tags no longer overflow a worker thread's stack and abort the Gitadel server.
- Restored automatic NixOS service recovery after crashes with `Restart=on-failure`, retaining the two-second restart delay.

## [0.6.1] - 2026-09-17

### Added

- Added `GITADEL_TOKEN_FILE` and the NixOS client `tokenFile` option for runtime secret files, including SOPS-managed credentials. Explicit token flags and `GITADEL_TOKEN` retain precedence.
- Added a submodule detail panel with the upstream repository, pinned commit, tracking branch when configured, safe repository and commit links, and copyable checkout instructions. Metadata comes from `.gitmodules` at the selected revision without following includes or contacting external hosts.

### Fixed

- Display Git submodules as pinned repository references instead of requesting file contents. Submodule clicks, direct links, and browser history now show the commit ID and a link to `.gitmodules` when available.
- Removed an obsolete organization route parameter from the navigation rail, restoring frontend type checking.

## [0.6.0] - 2026-09-16

### Added

- Added per-repository Git LFS usage in administration, with user and organization ownership, name and owner search, byte-range filters, space and name sorting, and ten-entry pagination.
- Added separate Git and Git LFS storage sizes to repository sidebars for anyone with repository read access. File trees mark LFS pointers with a badge and show the referenced object size, including in nested directories and historical revisions.
- Added capacity and usage to each storage target in administration. Filesystem targets show a bar splitting what Gitadel stores from what else shares the volume, alongside the free space remaining; object stores publish no capacity, so those targets report usage alone. Cards load with the LFS total the database already tracks, and a scan walks the destination on request to account for backup archives and anything an earlier migration left behind.
- Added repository icons. Maintainers upload and crop one in repository settings, and repositories without a manual icon adopt a conventional `icon.png`, `logo.png`, or `favicon.png` committed to the default branch, including under `static/`, `public/`, `assets/`, and `.github/`. Detection reads only the repository itself and never contacts an external host. Repositories with no icon fall back to a monogram.
- Added a separate `gitadel-cli` binary for token-authenticated repository, organization, SSH key, and administrator management. It supports CI environment credentials, JSON input/output, streamed backup downloads, and reconnecting progress streams.
- Added independent Nix packages, apps, and NixOS modules for the server and client.

### Changed

- Removed the unused direct HTTP body utility dependency, consolidated SSH key handling on russh's key implementation, and replaced rust-embed with a generated asset lookup. Release builds still embed the frontend; debug builds read it from disk on each request.
- Replaced runtime Git, Git LFS, and external SSH processes with in-process Sley, HTTP, and SSH implementations. SeaORM remains the database layer.
- Preserved detached and unborn HEADs and custom ref namespaces during native imports, and corrected zero-object fetch responses, shallow negotiation, integrity validation, and reflog expiry/locking behavior.
- Split the repository sidebar's size readout into Git, LFS, and total cells, collapsing to a single figure when a repository stores nothing in LFS.
- Moved the branch selector into the file tree header, where the branch it scopes is, and reduced the navigation rail to repository views while a repository is open.
- Kept Gitadel online during administrator-triggered LFS storage migrations. Git operations and LFS downloads remain available; uploads continue during copying and wait only for final cutover. Failed migrations retain the source target.

- Unified the NixOS service lifecycle around `services.gitadel.enable`, `package`, and `autoStart`. The default package comes from the pinned flake; `autoStart = false` keeps Gitadel and enabled Gitadel-owned runner units manually startable without boot edges, while preserving the runner's dependency ordering and persisted state. The shared host Docker service remains under independent NixOS control.

## [0.5.1] - 2026-09-04

### Fixed

- Corrected the Nix package's frontend dependency hash and OpenSSL build input so the released package builds reproducibly.

## [0.5.0] - 2026-09-04

### Added

- Added `topic:name` filtering to the global repository search, backed by the topics already stored for each accessible repository.
- Added Gitadel Actions backed by separately deployed namespace-owned Forgejo Runner v13.0.0 pools. Push workflows get durable DAG scheduling, exact-label assignment, short-lived repository credentials, bounded paginated logs, cancellation and runner-loss handling, commit summaries, run/job views, Forgejo v4 artifact upload and download, and same-repository release publishing. Personal and organization owners manage one-time runner registrations under **Settings → Actions**; each runner can serve every repository in that namespace. The first release supports static push and tag workflows and intentionally defers pull requests, schedules, dispatch, reruns, matrices, reusable workflows, cache, OIDC, and user-managed Actions secrets or variables.
- Added provider-based instance backups. Administrators can add tested filesystem and S3-compatible destinations under **Settings → Backups**, choose the destination first when creating a snapshot, assign an independent schedule to each provider, and remove any backup setup. Gitadel does not create a default provider. Archives include the database, repositories, issue and release assets, LFS data, SSH host key, and effective configuration under an integrity-checked manifest. S3 backups use multipart upload, verified object sizes, and direct restore. Gitadel pauses normal services for maintenance, streams progress to the open page, creates a safety backup before restore by default, rolls back failed replacement attempts, and restarts automatically.
- Added token-authenticated Git Smart HTTP push and clone support on the web origin. Private clones require an API token with `read`; pushes require `write`.
- Added scheduled repository integrity checks. The daily pass runs strict Git object validation, reads every LFS object through SHA-256 verification, checks stored attachment sizes, and records its result in the administrator activity log. **Administration → Maintenance** controls whether checks run, stores the UTC cron schedule, and shows the latest result.
- Added pluggable Git LFS object storage with tested local-filesystem and S3-compatible targets. **Administration → Storage** defines and removes destinations; **Administration → Git LFS** reports object count and logical bytes used, selects the active target, and shows live byte progress through maintenance restart. User-defined storage targets are available for instance backups. Filesystem targets keep backup archives in a safe sibling directory; S3 targets use a dedicated child prefix. The offline CLI supports target creation, conformance testing, and restartable copy/verify/cutover migrations with durable batches, SHA-256 verification, atomic selection, and source retention. Bare repositories, issue attachments, and release assets remain independent and local unless configured otherwise.
- Added per-user light, dark, and system theme preferences. The documented shadcn mode switcher in the top bar saves the selection to the account, while new accounts default to the browser or operating-system color preference.
- Added repository mirrors. The **New** action clones HTTPS upstreams as read-only repositories, retains every ref including tags, and synchronizes manually, hourly, every six hours, or daily. Repository lists and headers mark mirrors, mirror settings report synchronization state and upstream errors, and a mirror can be converted into a writable repository without losing refs or imported content.
- Added namespace-owned mirror identities. Personal and organization namespaces can store named access tokens for a git server. Gitadel detects GitHub, GitLab, Gitea, or Forgejo when the identity is saved. Selecting an identity during mirror creation selects and locks its namespace; public mirrors need no identity. GitHub tokens also import the upstream website, topics, issues, labels, authors, and comments on every synchronization.
- Added namespace-first navigation. The sidebar now keeps Explore first, links personal repositories and favorites, lists every organization membership, and opens repository indexes at `/{namespace}`. Repository breadcrumbs link back to their namespace, and the global **New** action offers card-based repository and organization creation flows.
- Added a namespace integration catalog with named connection instances. Accounts and organizations can connect the same provider more than once, configure each instance in a modal, disable it without deleting credentials, or remove it. Repositories link to a specific instance rather than an ambiguous provider-wide credential.
- Added repository-level Dokploy setup. Gitadel now groups environments under their projects, lists Applications and Compose resources as cards, creates projects, environments, and resources, and safely links an existing target without replacing another repository's source. New Applications require only a name, branch, and optional deployment server. New targets start with automatic deployment disabled; the linked card opens the exact Dokploy resource page and keeps build, environment, domain, and runtime configuration in Dokploy. The three setup stages retain their selections and form values when revisited.
- Added integration credential tests. A namespace owner can verify the stored URL and API key against the live platform from **Account settings → Integrations** before wiring anything up.
- Added Dokploy source binding. Each connection now names one authorized Dokploy Gitea provider, can create that provider and its Gitadel OAuth application in one setup flow, reports source health, and blocks repository setup until the exact provider is ready. Gitadel cleans up providers it created but leaves pre-existing providers alone.
- Added webhook delivery history. Every webhook delivery (push, ping, and redelivery) is now recorded with its event, payload, response status, response body, duration, and timestamp, viewable per hook in repository settings with a redeliver action for retrying a past delivery.
- Added repository webhook delivery APIs: list deliveries (`GET /api/v1/repos/{namespace}/{name}/hooks/{id}/deliveries`), fetch one delivery, and redeliver it (`POST .../deliveries/{delivery_id}/attempts`). History is capped at the 50 most recent deliveries per webhook.
- Added integrations. An external service is connected once under **Account settings → Integrations** for an account or organization. The connection belongs to that namespace, so only its owner can read or change it and repository events reach only the owning namespace's service. Dokploy is the first supported provider. Stored API keys remain masked unless the namespace owner explicitly reveals one, and an unreachable service never fails the Git operation that emitted an event.
- Added per-repository integration opt-out. A repository inherits its owner's integrations by default and can be excluded individually under its **Settings → Integrations**, for forks, archives, and mirrors that should never deploy.
- Added push payload commits. Push webhook deliveries now carry the pushed commits with their added, modified, and removed paths (renames as a removal plus an addition) and a `head_commit`, so consumers filtering on changed paths — such as Dokploy watch paths — work instead of silently matching nothing.
- Added release and tag markers in commit history. A commit that carries a tag or a published release shows it as a chip and a marker on the timeline, with a separator naming the release, when it was published, and how many commits landed since the previous one. The commit page carries the same chips.
- Added provider-driven OpenID Connect authentication. Administrators manage password, passkey, and identity-provider access together under **Administration → Access**; every enabled provider appears directly on the sign-in page and can be disabled independently without a separate single sign-on switch.
- Added optional embedded HTTPS termination with PEM certificate and private-key configuration through TOML, environment variables, or CLI flags, allowing passkeys to work on trusted local and mesh-network origins without a separate reverse proxy.

### Changed

- Split the frontend's monolithic API client, repository page state, account settings state, and caches into domain-focused modules with shared validated transport and authorization-scoped loading. Split backup archives, integration transport, blob-store targets, and repository services into focused backend modules while preserving their public behavior.
- Unified repeated provider and connection management surfaces around reusable add, status, configure, enable, and remove cards across integrations, Actions runners, backups, storage, and OpenID Connect providers.
- Made the sign-in page remember and label the last successful password, passkey, or identity-provider method.
- Changed repository integrations from inherit-with-opt-out to explicit opt-in: each repository enables an integration under its own settings, and newly created repositories start disabled. Existing repositories keep their current behavior through a migration.
- Made repository integrations independently named instances. A repository can attach the same account or organization connection multiple times, rename each attachment, and give each one its own target and provider configuration. The add dialog now presents configured connections as cards and can create a new connection inline using the same reusable cards and credential editor as account settings.
- Made integrations provider-generic end to end: one registry entry owns provider metadata and its implementation, while repository events flow through a shared event/context contract. Provider-owned repository settings are validated before storage, and optional resource listing, linking, and manual actions remain capabilities rather than core assumptions.
- Made Dokploy repository-source setup use selectable provider cards and default new provider names to the administrator-configured instance name.
- Made username changes save on Enter without requiring the current password or a separate update button.
- Made general instance settings and favicon uploads save as soon as they change, removing the separate save step.
- Unified account and instance administration under one **Settings** route and moved its link to the bottom of the global sidebar. Administrators get Appearance, Access, Backups, and Activity sections alongside account settings. Repository and integration settings use the same section-first navigation, bordered panels, responsive layouts, and URL-addressable tabs.
- Split account security settings into focused Authentication, SSH keys, and API tokens pages, and moved mirror identities into each personal or organization namespace.
- Moved default repository visibility from instance administration to each account's settings. Repository creation now uses the creating account's preference when visibility is omitted.
- Made the repository file tree resizable on wide screens. Drag or keyboard-nudge the divider between the tree and the file preview to read deeply nested and long file names, and the chosen width is remembered per browser.
- Made webhook delivery history open on the five most recent deliveries, with a "Show more" button for the rest of the recorded history.
- Moved repository confirmations — pings, redeliveries, webhook and release changes, settings saves, issue updates — into toasts instead of a banner above the repository view.
- Made Dokploy setup a tested, staged flow. New connections must pass a credential check before they are saved, then continue to repository-source setup without closing the dialog. The connection also stores the Gitadel URL that Dokploy containers can reach and applies it to Gitadel-managed Gitea providers.
- Moved the repository branch selector into the repository toolbar. The file-tree header now shows the selected branch, commit ID, and relative commit age, links the exact timestamp on hover, and opens that branch's timestamped commit history.
- Updated the global search prompt glyph to use the active theme's foreground color instead of the accent color.

### Fixed

- Fixed repository settings failing with "The server returned an invalid response." The browser rejected identifiers that are not RFC 9562 version-tagged UUIDs, so a single legacy webhook row broke the whole settings view; identifiers are now validated by shape only.
- Fixed Gitadel-created Dokploy Gitea providers opening a doubled-slash OAuth URL that returned 404. Gitadel now removes the URL parser's trailing root slash before sending its public URL to Dokploy.
- Fixed **Deploy now** reporting a failure after Dokploy had already accepted an Application deployment. Self-hosted Dokploy returns an empty successful response, which Gitadel now accepts without attempting to decode as JSON.
- Fixed annotated tags pointing at their own tag object instead of the commit they name, which made the tags page and any tag-driven navigation resolve to an object that is not a commit.
- Fixed repository ZIP and TAR.GZ downloads returning an empty or invalid response when opened from the repository sidebar.

## [0.4.0] - 2026-08-22

### Added

- Added a shared application shell with breadcrumbs, a collapsible desktop rail, mobile navigation, an account menu, and repository creation from anywhere in the signed-in interface.
- Added a command palette, opened with Ctrl/Command+K or `/`, for searching repositories, reopening recent projects, and jumping to common destinations.
- Added profile-picture upload, cropping, zooming, keyboard repositioning, removal, and cache-busted avatar display. Gitadel stores the finished 512-pixel PNG and records changes in the audit log.
- Added repository storage size, including Git LFS objects, and commit totals to the repository metadata sidebar. Both calculations use bounded concurrency and server-side caches.
- Added a frontend type-check command and a flake-native development shell with the Rust toolchain pinned from `rust-toolchain.toml`.

### Changed

- Redesigned the repository browser as a full-width, three-column workspace with independent scrolling for the tree, file preview, and metadata sidebar on wide screens.
- Moved repository, account, and instance navigation into the shared rail, and simplified the Explore, Settings, Administration, and Changelog pages around the common shell.
- Kept repository clone controls, description, topics, counts, and language statistics visible across repository views. Branch selection now lives in the tree or metadata toolbar instead of a duplicate default-branch row.
- Made Explore search and favorites shareable through URL parameters, taught filtered views to load every available page, and made repository activity totals easier to scan.
- Optimized release binaries with full link-time optimization, single-unit code generation, abort-on-panic behavior, and symbol stripping.
- Made repository pages render their critical content before supplementary size and commit-count scans finish, then refresh those metrics in the background.
- Reworked repository discovery to authorize repositories in bulk, parallelized overview analysis, bounded expensive Git work, and cached repository overviews, language statistics, commit totals, and storage measurements.
- Added intent-based repository preloading, idle command-palette warming, cached repository indexes, and deduplicated application-state initialization.
- Kept the complete Material Icon Theme while moving its manifest and 1,250 SVGs out of the JavaScript graph; versioned icons now load on demand and use immutable browser caching.
- Added Brotli and gzip response compression plus immutable cache headers for versioned frontend assets.
- Lazy-loaded syntax highlighting, bounded rich diff rendering, and added a fast unified fallback for large patches.
- Replaced the devenv setup with direnv and `nix develop`, and made release builds install frozen frontend dependencies and require the Cargo lockfile.

### Fixed

- Added a selection-based clipboard fallback for clone URLs on plain HTTP or in browsers that deny the Clipboard API, with bottom-right Sonner notifications for success and failure.
- Kept language statistics alive while switching repository tabs, loaded them when opening a non-code view directly, and cancelled obsolete repository requests after route changes.
- Pointed Explore's infinite-scroll observer at the application shell's scroll container.
- Kept long source lines and rendered README content inside their own preview scroller instead of stretching the repository page.
- Invalidated cached repository sizes after pushes and LFS uploads.
- Included the Pierre diff renderer dependency used by commit patch views.
- Prevented concurrent repository-size invalidation and background measurement from retaining stale results.
- Prevented oversized source files and commit patches from monopolizing the browser main thread.

### Removed

- Removed duplicated page headers, the old repository header, and route-local navigation and repository-creation controls now owned by the application shell.
- Removed the devenv configuration files.
- Removed the Rust test modules, Cargo test harness, Nix package checks, and NixOS virtual-machine test.

## [0.3.0] - 2026-08-22

### Added

- Added a changelog page that renders the release notes embedded in the running binary, so an instance always documents the version it is serving.

### Changed

- Committed repository topics as soon as Enter, space, or comma is pressed and removed the save and cancel buttons, so editing a topic list no longer needs a separate confirmation step.
- Outlined topic badges so they separate from the sidebar background.
- Turned the default branch setting into a list of the repository's existing branches instead of a free-text field.
- Split repository settings into General, Location, Webhooks, and Danger zone tabs.
- Moved editing the repository description out of the settings page, leaving the in-place editor on the repository itself as the only place it is changed.

### Fixed

- Rendered sanitized HTML, images, badges, and repository-relative links in Markdown files and repository READMEs.

## [0.2.0] - 2026-08-22

### Added

- Added a repository settings view covering renames, transfers between owned namespaces, visibility, and the default branch, leaving an alias behind so old clone URLs keep working.
- Added a repository lifecycle of archiving, soft deletion with a recovery period, restoration, and permanent purging.
- Added repository topics stored in their own table, editable from the sidebar, with suggestions drawn from every repository the viewer can already see.
- Added in-place editing of the repository description from the sidebar.
- Added repository push webhooks with GitHub-style CRUD and ping APIs, signed deliveries, delivery status, and repository settings controls.
- Added account settings for changing usernames and passwords, including personal repository namespace updates and revocation of other browser sessions after password changes.
- Added modal SSH-key and API-token creation, one-time token copying, destructive-action confirmations, and Sonner notifications across account settings.
- Added OAuth application management to settings, covering registration, secret rotation, and revocation.
- Added administrator-supplied light and dark favicons stored in the database, with the bundled marks served as fallbacks.
- Added a paginated repository overview so large instances no longer load every repository at once.
- Added NixOS module options for the database URL, session and invitation lifetimes, secrets through an `environmentFile`, and declarative bootstrapping of the first administrator.
- Added a `nix develop` shell, a flake formatter, and a NixOS virtual-machine test that boots the service, bootstraps an administrator, and restarts it.

### Changed

- Bootstrapped the repository page from a single preloaded request set and cached navigation payloads, so moving between pages no longer refetches unchanged data.

### Fixed

- Stopped the repository toolbar from shifting when switching between the code and settings views.
- Enforced repository-specific OAuth scopes for repository discovery, Git HTTP cloning, and LFS access.
- Preserved the OAuth applications settings destination when authentication is required.
- Hardened OAuth consent and token responses against framing and credential caching.
- Repaired `nix build` by refreshing the stale frontend dependency hash and giving the sandbox a CA bundle for the webhook tests.
- Scoped the frontend dependency derivation to the manifest and lockfile so editing frontend sources no longer reinstalls packages.
- Defaulted `services.gitadel.package` to the flake's own build and stopped the NixOS module from setting `nixpkgs.overlays`, which conflicted with configurations that set `nixpkgs.pkgs`.
- Granted `CAP_NET_BIND_SERVICE` when Gitadel listens on a privileged HTTP or SSH port, and delegated state directory creation to systemd.

## [0.1.0] - 2026-08-22

Initial release.

### Added

- Public and private repositories under user and organization namespaces, with favorites, search, filtering, and daily commit activity.
- SSH push and clone, repository creation on first push, and Smart HTTP fetch for public repositories.
- Git LFS object transfer, file locking, lock verification, and unlocking.
- Repository browsing for branches, tags, trees, files, raw content, commit history, commit details, and diffs.
- Rendered Markdown, syntax-highlighted source and fenced code blocks, Material file icons, and per-language source statistics.
- Password and passkey authentication, server-side sessions, invitations, SSH keys, and scoped API tokens.
- OAuth 2.0 authorization-code applications with consent, scoped access tokens, and token authentication.
- Gitea-compatible repository and branch API endpoints for external clients.
- Organization membership, repository collaborators, visibility controls, and per-repository access grants.
- Administrator instance settings and an audit log for security-sensitive actions.
- CLI commands for repository creation and integrity-checked offline backup and restore.
- Docker Compose and NixOS deployment, a portable SQLite-backed data directory, and an embedded SvelteKit frontend.

[Unreleased]: https://github.com/Fractal-Tess/gitadel/compare/v0.24.0...HEAD
[0.24.0]: https://github.com/Fractal-Tess/gitadel/compare/2d17b576ab5f6a8fbf3d35fd3034b4959618d7fe...v0.24.0
[0.23.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.22.0...2d17b576ab5f6a8fbf3d35fd3034b4959618d7fe
[0.22.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.13.1...v0.14.0
[0.13.1]: https://github.com/Fractal-Tess/gitadel/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/Fractal-Tess/gitadel/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/Fractal-Tess/gitadel/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.6.2...v0.7.0
[0.6.2]: https://github.com/Fractal-Tess/gitadel/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/Fractal-Tess/gitadel/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/Fractal-Tess/gitadel/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Fractal-Tess/gitadel/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Fractal-Tess/gitadel/releases/tag/v0.1.0
