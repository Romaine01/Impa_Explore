#!/usr/bin/env bash
set -euo pipefail

# Only this loopback replica set is eligible for database-backed QA tests.
qa_port="${QA_MONGO_PORT:-27028}"
if [[ ! "$qa_port" =~ ^[0-9]{4,5}$ ]] || (( qa_port < 1024 || qa_port > 65535 )); then
  echo 'QA_MONGO_PORT must be a local non-privileged TCP port.' >&2
  exit 2
fi
qa_uri="mongodb://127.0.0.1:${qa_port}/?replicaSet=impaexplore-rs&directConnection=true&serverSelectionTimeoutMS=3000"
export QA_MONGO_PORT="$qa_port"

if ! command -v mongosh >/dev/null 2>&1; then
  echo 'mongosh is required for the QA safety gate.' >&2
  exit 2
fi

if ! mongosh "$qa_uri" --quiet --eval '
  const hello = db.adminCommand({hello: 1});
  if (hello.setName !== "impaexplore-rs" || hello.isWritablePrimary !== true || hello.me !== "127.0.0.1:" + process.env.QA_MONGO_PORT) {
    quit(2);
  }
' >/dev/null; then
  echo 'QA safety gate failed: expected a writable impaexplore-rs PRIMARY on loopback.' >&2
  exit 2
fi

export MONGODB_URI="$qa_uri"
export MONGODB_TEST_URI="$qa_uri"
export MONGODB_DATABASE="impaexplore_qa"
export RESEND_AUTO_DELIVER=false
export AWS_BUCKET=
cd "$(dirname "$0")/.."
# Manual fixture helpers are intentionally excluded from the regular suite.
cargo test -- --include-ignored --skip write_local_qa_verification_link --skip seed_published_guide_tour_and_joiners_departure --test-threads=1
