# Deployment — GitHub Pages

The site deploys to **GitHub Pages** via `.github/workflows/pages.yml`.
Every push to `main` triggers a fresh build and publish. Manual
`workflow_dispatch` is also enabled for redeploys without a code push.

## One-time setup (per repository)

These steps are done once by a repository admin before the first
deploy. After this, every push to `main` deploys automatically.

1. **Push the code to GitHub.**
   - `git remote add origin git@github.com:<org>/<repo>.git`
   - `git push -u origin main`
2. **Enable Pages in repo settings.**
   - Settings → Pages → "Source" → **GitHub Actions** (not "Deploy from a branch").
3. **Confirm the first deploy.**
   - The next push to `main` triggers `.github/workflows/pages.yml`.
   - Watch it in Actions → Deploy to GitHub Pages.
   - On success, Settings → Pages shows the live URL: `https://<org>.github.io/<repo>/`.

## What the workflow does

```
build job:
  ├─ checkout
  ├─ install Rust + Pagefind (npm i -g pagefind)
  ├─ make site             ← cargo run --bin build-site
  ├─ pagefind --site dist  ← writes dist/pagefind/
  └─ upload-pages-artifact (dist/)

deploy job:
  └─ actions/deploy-pages   ← publishes the artifact under github-pages env
```

Total runtime: ~3 min cold, ~90 s with cache.

## How URLs work

The site is **relative-path safe by design**. Every `href` in the
rendered HTML uses the `assets_prefix` parameter on `chrome::header_v2`
(empty string for pages at `dist/` root, `"../"` for pages under
`dist/role/`). This means the same `dist/` tree works at all of:

- `file:///Users/.../dist/index.html` (local review)
- `https://<org>.github.io/<repo>/` (GitHub Pages with repo path)
- `https://example.gov/coe-closeout-site/` (custom domain in a subdir)

If you ever need to flip to absolute paths (e.g. for a CDN), the only
change is to add a `base_url` field on `BuildConfig` and prepend it in
`chrome::header_v2`. The workflow already calls `actions/configure-pages`
which exposes the right values via env vars.

## Rolling back

If a deploy regresses the live site:

1. Go to **Actions → Deploy to GitHub Pages**.
2. Open the previous successful run.
3. Click **Re-run all jobs**.
4. The previous build redeploys verbatim — no code revert needed.

For a true rollback (revert the code as well):

```sh
git revert <bad-commit-sha>
git push origin main
```

The push triggers a new build of the reverted code; Pages republishes it.

## Custom domain (optional)

To serve at `coe-closeout.example.gov` instead of `<org>.github.io/<repo>`:

1. Settings → Pages → "Custom domain" → enter the domain.
2. Add a DNS record per GitHub's instructions
   ([docs](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site)).
3. Add a `CNAME` file at the dist root by appending it to
   `assets::mirror_all` in `src/main.rs` (one-line change).

Until that's done the site lives at the default `<org>.github.io/<repo>`
URL.

## Pre-deploy checks

Before merging anything to `main` that will redeploy:

```sh
make ci         # fmt + clippy + tests + build (must be green)
make all        # site + search index
npx -y @axe-core/cli dist/index.html   # a11y spot-check (see docs/ACCESSIBILITY.md)
```

A failing `make ci` blocks the PR via the existing CI workflow. The
Pages workflow does not re-run those checks — it assumes `main` is
always green.

## Monitoring deploys

GitHub publishes a [status badge](https://docs.github.com/en/actions/monitoring-and-troubleshooting-workflows/adding-a-workflow-status-badge)
URL pattern for every workflow:

```
https://github.com/<org>/<repo>/actions/workflows/pages.yml/badge.svg
```

Add it to README.md once the org/repo path is finalized.
