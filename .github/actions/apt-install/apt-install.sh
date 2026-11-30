#!/usr/bin/env bash
# Install apt packages on a GitHub-hosted Ubuntu runner (with no packages it
# only points apt at a working mirror and refreshes the lists, for steps such
# as `playwright install --with-deps` that call apt themselves).
# Adapted from batna-app main: scripts/ci-apt-install.sh.
# Runners have lost their Ubuntu mirror more than once: on 2026-11-11 they
# could not resolve azure.archive.ubuntu.com nor archive.ubuntu.com, and on
# 2026-11-30 the image's us-east-1.ec2.archive.ubuntu.com mirror and
# security.ubuntu.com refused connections (Steps nightly, faketime). This
# picks the first Ubuntu mirror whose name resolves, points every apt source
# at it (whatever regional mirror the image uses), and time-boxes each try;
# a failed try moves on to the next mirror.
#
# Usage: apt-install.sh [--chromium-deps <playwright-cli>] [package...]
set -euo pipefail

browser=
if [[ ${1:-} == --chromium-deps ]]; then
  browser=$2
  shift 2
fi

mirrors=(
  http://azure.archive.ubuntu.com/ubuntu
  http://archive.ubuntu.com/ubuntu
  http://mirrors.edge.kernel.org/ubuntu
  http://mirrors.mit.edu/ubuntu
)
opts=(-o Acquire::http::Timeout=20 -o Acquire::Retries=1)

# Any *.archive.ubuntu.com (azure., us-east-1.ec2., ...), archive. and
# security.ubuntu.com, or a mirror an earlier try put there.
ubuntu_sources='https?://([a-z0-9-]+\.)*(archive|security)\.ubuntu\.com/ubuntu|https?://mirrors\.(edge\.kernel\.org|mit\.edu)/ubuntu'

point_apt_at() {
  sudo find /etc/apt -type f \( -name '*.txt' -o -name '*.list' -o -name '*.sources' \) \
    -exec sed -E -i "s#$ubuntu_sources#$1#g" {} +
}

install_packages() {
  if [[ -n "$browser" ]]; then
    sudo timeout 600 "$browser" install-deps chromium
  elif (($# > 0)); then
    sudo timeout 600 apt-get "${opts[@]}" install -y "$@"
  fi
}

for mirror in "${mirrors[@]}"; do
  host=${mirror#http://}
  host=${host%%/*}
  if ! getent hosts "$host" >/dev/null; then
    echo "::warning::$host does not resolve; trying the next mirror"
    continue
  fi
  point_apt_at "$mirror"
  if sudo timeout 240 apt-get "${opts[@]}" update &&
    install_packages "$@"; then
    exit 0
  fi
  echo "::warning::apt via $host failed; trying the next mirror"
done
echo "::error::no Ubuntu mirror worked"
exit 1
