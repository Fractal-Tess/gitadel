#!/usr/bin/env bash
# Disposable private package and server. Requires a built Gitadel executable,
# npm, Bun, curl and jq. Run with bash scripts/npm-smoke.sh /path/to/gitadel.
set -Eeuo pipefail
trap 'printf "npm smoke failed on line %s\n" "$LINENO" >&2' ERR
server=$(realpath "${1:?pass the Gitadel executable}")
scratch=$(mktemp -d)
pid=
cleanup() {
    if [[ -n "$pid" ]]; then kill -TERM "$pid" 2>/dev/null || true; wait "$pid" || true; fi
    rm -r -- "$scratch"
}
trap cleanup EXIT
cd "$scratch"
chmod 700 .
export NPM_CONFIG_USERCONFIG="$scratch/npmrc" NPM_CONFIG_GLOBALCONFIG="$scratch/npm-global"
export NPM_CONFIG_CACHE="$scratch/npm-cache" BUN_INSTALL_CACHE_DIR="$scratch/bun-cache"
base=http://127.0.0.1:3137
args=(--config "$scratch/empty.toml" --bind 127.0.0.1:3137 --public-url "$base"
    --ssh-bind 127.0.0.1:2237 --database-url "sqlite://$scratch/gitadel.db?mode=rwc"
    --repository-root "$scratch/repositories" --lfs-root "$scratch/lfs"
    --registry-root "$scratch/registry" --ssh-host-key "$scratch/ssh-host")
test -z "$(ss -ltnH '( sport = :3137 or sport = :2237 )')"
printf '%s\n' 'smoke-password-123456' | "$server" "${args[@]}" --bootstrap-admin smoke --password-stdin
"$server" "${args[@]}" >server.log 2>&1 &
pid=$!
for attempt in {1..100}; do
    if curl -fs "$base/healthz" >/dev/null; then break; fi
    if ! kill -0 "$pid" 2>/dev/null; then cat server.log >&2; exit 1; fi
    sleep .2
done
post() {
    curl -fsS -b "$scratch/session" -c "$scratch/session" -H 'Content-Type: application/json' \
        --data "$2" "$base/api/v1$1"
}
post /auth/login '{"username":"smoke","password":"smoke-password-123456"}' >/dev/null
post /organizations '{"slug":"smoke-org","display_name":"Smoke Org"}' >/dev/null
post /repositories '{"namespace":"smoke-org","name":"packages","visibility":"private","object_format":"sha1"}' >/dev/null
post /repositories '{"namespace":"smoke","name":"packages","visibility":"private","object_format":"sha1"}' >/dev/null
reader=$(post /me/tokens '{"name":"read","scopes":["npm_read"]}' | jq -er .token)
publisher=$(post /me/tokens '{"name":"publish","scopes":["npm_read","npm_publish"]}' | jq -er .token)
only_publish=$(post /me/tokens '{"name":"publish only","scopes":["npm_publish"]}' | jq -er .token)
generic=$(post /me/tokens '{"name":"generic API","scopes":["read","write"]}' | jq -er .token)
invitation=$(post /invitations '{}' | jq -er .token)
curl -fsS -c "$scratch/outsider-session" -H 'Content-Type: application/json' \
    --data "$(jq -nc --arg token "$invitation" '{token:$token,username:"outsider",password:"smoke-outsider-123456"}')" \
    "$base/api/v1/register" >/dev/null
outsider=$(curl -fsS -b "$scratch/outsider-session" -H 'Content-Type: application/json' \
    --data '{"name":"outsider","scopes":["npm_read","npm_publish"]}' "$base/api/v1/me/tokens" | jq -er .token)
mkdir publisher installer personal
printf '%s\n' '@kinetic:registry=http://127.0.0.1:3137/npm/smoke-org/packages/' \
    '//127.0.0.1:3137/npm/smoke-org/packages/:_authToken=${GITADEL_NPM_TOKEN}' > publisher/.npmrc
cp publisher/.npmrc installer/.npmrc
printf '%s\n' '@kinetic:registry=http://127.0.0.1:3137/npm/smoke/packages/' \
    '//127.0.0.1:3137/npm/smoke/packages/:_authToken=${GITADEL_NPM_TOKEN}' > personal/.npmrc
printf '%s\n' '{"name":"@kinetic/registry-smoke","version":"1.0.0","bin":{"kinetic":"kinetic.js"},"files":["kinetic.js"]}' > publisher/package.json
printf '%s\n' '#!/usr/bin/env node' 'console.log("kinetic smoke 1.0.0")' > publisher/kinetic.js
chmod +x publisher/kinetic.js
cp publisher/{package.json,kinetic.js} personal/
(cd personal && GITADEL_NPM_TOKEN="$publisher" npm publish --access restricted)
(
    cd publisher
    GITADEL_NPM_TOKEN="$publisher" npm publish --access restricted
    if GITADEL_NPM_TOKEN="$publisher" npm publish --access restricted > "$scratch/duplicate.log" 2>&1; then
        echo 'Duplicate version was accepted' >&2; exit 1
    fi
    rg -qi '409|already published|previously published|cannot publish over' "$scratch/duplicate.log"
    GITADEL_NPM_TOKEN="$publisher" npm pkg set version=1.0.1
    if GITADEL_NPM_TOKEN="$reader" npm publish --access restricted > "$scratch/reader.log" 2>&1; then
        echo 'Read-only token published' >&2; exit 1
    fi
    rg -qi '403|forbidden' "$scratch/reader.log"
    GITADEL_NPM_TOKEN="$publisher" bun publish --access restricted
)
pack="$base/npm/smoke-org/packages/@kinetic%2fregistry-smoke"
curl -fsS -H "Authorization: Bearer $reader" "$pack" > metadata.json
jq -e '.["dist-tags"].latest == "1.0.1" and (.versions["1.0.0"].dist.integrity | startswith("sha512-"))' metadata.json
tarball=$(jq -er '.versions["1.0.0"].dist.tarball' metadata.json)
curl -fsS -H "Authorization: Bearer $reader" "$tarball" > package.tgz
expected=$(jq -er '.versions["1.0.0"].dist.integrity' metadata.json)
curl -fsS -H "Authorization: Bearer $reader" "$pack/1.0.0" \
    | jq -e --arg integrity "$expected" '.version == "1.0.0" and .dist.integrity == $integrity'
actual=sha512-$(openssl dgst -sha512 -binary package.tgz | openssl base64 -A)
test "$expected" = "$actual"
for url in "$pack" "$tarball"; do
    test "$(curl -sS -o /dev/null -w '%{http_code}' "$url")" = 401
    test "$(curl -sS -o /dev/null -w '%{http_code}' -H "Authorization: Bearer $only_publish" "$url")" = 403
    test "$(curl -sS -o /dev/null -w '%{http_code}' -H "Authorization: Bearer $generic" "$url")" = 403
    test "$(curl -sS -o /dev/null -w '%{http_code}' -H "Authorization: Bearer $outsider" "$url")" = 404
done
post /organizations/smoke-org/members '{"username":"outsider","role":"member"}' >/dev/null
curl -fsS -H "Authorization: Bearer $outsider" "$tarball" > member.tgz
cmp package.tgz member.tgz
post /repositories/smoke/packages/collaborators '{"username":"outsider","role":"read"}' >/dev/null
personal_pack="$base/npm/smoke/packages/@kinetic%2fregistry-smoke"
personal_tarball=$(curl -fsS -H "Authorization: Bearer $outsider" "$personal_pack" \
    | jq -er '.versions["1.0.0"].dist.tarball')
curl -fsS -H "Authorization: Bearer $outsider" "$personal_tarball" > collaborator.tgz
cmp package.tgz collaborator.tgz
status=$(curl -sS -o /dev/null -w '%{http_code}' -X PUT -H "Authorization: Bearer $outsider" --data '{}' "$personal_pack")
[[ "$status" == 403 || "$status" == 404 ]]
(
    cd installer
    printf '%s\n' '{"name":"installer","private":true}' > package.json
    GITADEL_NPM_TOKEN="$reader" bun add --exact @kinetic/registry-smoke@1.0.0
    test "$(bun run kinetic --version)" = 'kinetic smoke 1.0.0'
    rm -r node_modules
    BUN_INSTALL_CACHE_DIR="$scratch/bun-fresh-cache" GITADEL_NPM_TOKEN="$reader" bun install --frozen-lockfile
    test "$(bun run kinetic --version)" = 'kinetic smoke 1.0.0'
    for token in "$reader" "$publisher" "$only_publish" "$generic" "$outsider"; do
        if rg -qF "$token" package.json bun.lock; then echo 'Credentials leaked into project files' >&2; exit 1; fi
    done
)
test "$(curl -sS -o /dev/null -w '%{http_code}' "$base/v2/")" = 401
echo 'npm and Bun smoke passed, including anonymous and scope denials.'
