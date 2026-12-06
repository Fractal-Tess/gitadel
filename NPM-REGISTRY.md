# Private npm packages

Use the Gitadel repository URL as the registry boundary. For Kinetic on vd,
put this in the consuming and publishing projects' `.npmrc`:

```ini
@kinetic:registry=http://vd.netbird.cloud:3030/npm/twofold/kinetic/
//vd.netbird.cloud:3030/npm/twofold/kinetic/:_authToken=${GITADEL_NPM_TOKEN}
```

Use this HTTP endpoint over the existing private mesh. For an instance
configured with TLS, use its configured HTTPS origin. Unrelated scopes and
unscoped packages use the project's existing registry configuration.

Create a Gitadel personal token with `npm_read` for installations. For
publishing, use a separate token with `npm_publish` and `npm_read`, since
publish clients may read current metadata. The token grants a capability;
the account must also have read or write access to the repository.
Members with organization access and repository collaborators follow
Gitadel's existing repository permissions. Archived and mirrored
repositories are read-only.

The existing `POST /api/v1/me/tokens` accepts these scopes from a signed-in
browser session. For example, on your Gitadel origin, run this in the
browser console to create a read token:

```js
const response = await fetch('/api/v1/me/tokens', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    name: 'Kinetic npm installer',
    scopes: ['npm_read'],
    expires_in_days: 30,
  }),
});
if (!response.ok) throw new Error(`Token creation returned ${response.status}`);
const { token } = await response.json();
await navigator.clipboard.writeText(token);
```

On plain HTTP where the clipboard API is unavailable, retrieve the token from
the request's response in your browser's Network panel. Store it in your CI
secret store or password manager and inject it as `GITADEL_NPM_TOKEN`.
Keep the variable reference in `.npmrc` and keep the actual token out of
`package.json`, lockfiles, URLs, and commits.

```sh
npm publish --access restricted
bun add --exact @kinetic/cli@1.2.3
bun install --frozen-lockfile
bun run kinetic --version
```

The MVP supports scoped packages, canonical semantic versions, and the
`latest` tag. The last successful publish sets `latest`. Every published
version is immutable and gets a SHA-512 integrity value computed from its
stored compressed tarball. The compressed tarball limit is 16 MiB. Tarballs
and metadata require authentication, even on a public Gitadel repository.
There is no unpublish or separate dist-tag editing endpoint. Package data
is included in Gitadel's database backup and follows the repository on rename.
Gitadel's OCI registry remains under `/v2/`.

Run `bash scripts/npm-smoke.sh /path/to/gitadel` to exercise a disposable
server, npm and Bun publishes, and installation with fresh local caches.
