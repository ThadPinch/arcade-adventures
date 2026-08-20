#!/usr/bin/env bash
# Pull Everett's latest changes (upstream = EP12355/Arcade-game) into this
# deploy mirror and push them, which triggers a new DigitalOcean deploy.
set -euo pipefail
cd "$(dirname "$0")/.."

git fetch upstream
git merge --no-edit upstream/main
git push origin main
echo "Pushed. Watch the deploy with: doctl apps list-deployments \$(doctl apps list --format ID,Spec.Name --no-header | awk '/arcade-adventures/{print \$1}')"
