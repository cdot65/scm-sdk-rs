# Forgejo Workflows on `docs/scm-github-pages`

This branch intentionally defines no Forgejo Actions YAML workflows.

The documentation site (`docs-site/`) is built and deployed to GitHub Pages via
`.github/workflows/docs-deploy.yml` on the `github.com/cdot65/scm-sdk-rs` push
mirror. Keeping `.forgejo/workflows/` present with no YAML files prevents
Forgejo Actions from falling back to `.github/workflows/` or queuing legacy
pre-reset `ubuntu-latest` CI runs on documentation pushes and pull requests.
