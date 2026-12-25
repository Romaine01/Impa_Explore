"""Disposable loopback Admin MFA integration smoke; never prints secrets or codes."""

import base64
import hashlib
import hmac
import importlib.util
import json
import os
from pathlib import Path
import struct
import subprocess
import time
import uuid

helper = Path(__file__).with_name("qa-auth-api-smoke.py")
spec = importlib.util.spec_from_file_location("qa_auth", helper)
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)


def totp(secret, step):
    key = base64.b32decode(secret)
    digest = hmac.new(key, struct.pack(">Q", step), hashlib.sha1).digest()
    offset = digest[-1] & 15
    value = struct.unpack(">I", digest[offset:offset + 4])[0] & 0x7fffffff
    return f"{value % 1_000_000:06d}"


def expect(actual, wanted, label):
    if actual != wanted:
        raise AssertionError(f"{label}: status {actual}, expected {wanted}")


def main():
    qa.safety_gate()
    password_file = Path("/private/tmp/impaexplore-qa-b-password")
    if password_file.stat().st_mode & 0o077:
        raise RuntimeError("password file must be private")
    password = password_file.read_text().strip()
    account = "qa71b-admin@example.test"
    session = qa.Session()
    expect(session.call("GET", "/api/v1/admin/dashboard-summary")[0], 401, "guest_admin")
    expect(session.login(account, password)[0], 403, "general_admin_login")
    status, start = session.login(account, password, admin=True)
    expect(status, 200, "admin_start")
    if start.get("mfa_required") is not True or "user" in start:
        raise AssertionError("admin challenge response granted a user")
    expect(session.call("GET", "/api/v1/admin/dashboard-summary")[0], 401, "pending_admin_api")
    expect(session.call("GET", "/api/v1/workspaces/admin")[0], 401, "pending_admin_workspace")
    status, state = session.call("GET", "/api/v1/auth/admin-mfa/status")
    expect(status, 200, "challenge_status")
    results = {"general_login_blocked": True, "pending_admin_blocked": True, "enrolled_at_start": state.get("enrolled")}
    if not state.get("enrolled"):
        status, setup = session.call("POST", "/api/v1/auth/admin-mfa/setup", {})
        expect(status, 200, "setup")
        secret = setup["secret"]
        if not setup["uri"].startswith("otpauth://totp/"):
            raise AssertionError("missing provisioning URI")
        wrong = session.call("POST", "/api/v1/auth/admin-mfa/confirm", {"code": "000000"})[0]
        expect(wrong, 422, "bad_enrollment_code")
        enrollment_code = totp(secret, int(time.time()) // 30)
        status, confirmed = session.call("POST", "/api/v1/auth/admin-mfa/confirm", {"code": enrollment_code})
        expect(status, 200, "confirm")
        codes = confirmed.get("recovery_codes", [])
        if len(codes) != 8:
            raise AssertionError("recovery codes not issued once")
        results["enrollment_confirmed"] = True
    else:
        raise RuntimeError("QA Admin already enrolled; use fresh disposable fixture for full smoke")
    expect(session.call("GET", "/api/v1/workspaces/admin")[0], 200, "full_admin_workspace")
    results["full_admin_allowed"] = True
    regenerate_status, regenerated = session.call("POST", "/api/v1/admin/mfa/recovery-regenerate", {})
    expect(regenerate_status, 200, "recovery_regeneration")
    new_codes = regenerated.get("recovery_codes", [])
    if len(new_codes) != 8 or new_codes == codes:
        raise AssertionError("recovery regeneration did not replace codes")
    results["recovery_regenerated"] = True
    expect(session.call("POST", "/api/v1/auth/logout", {})[0], 200, "logout")
    expect(session.call("GET", "/api/v1/admin/dashboard-summary")[0], 401, "after_logout")
    status, start = session.login(account, password, admin=True)
    expect(status, 200, "second_admin_start")
    if start.get("redirect") != "/admin/mfa/challenge":
        raise AssertionError("enrolled Admin did not receive TOTP challenge")
    expect(session.call("POST", "/api/v1/auth/admin-mfa/verify", {"code": enrollment_code})[0], 422, "enrollment_code_replay")
    valid_code = totp(secret, int(time.time()) // 30 + 1)
    expect(session.call("POST", "/api/v1/auth/admin-mfa/verify", {"code": valid_code})[0], 200, "valid_totp_login")
    expect(session.call("GET", "/api/v1/admin/dashboard-summary")[0], 200, "totp_admin_api")
    expect(session.call("POST", "/api/v1/auth/logout", {})[0], 200, "second_logout")
    expect(session.login(account, password, admin=True)[0], 200, "third_admin_start")
    expect(session.call("POST", "/api/v1/auth/admin-mfa/verify", {"code": valid_code})[0], 422, "totp_replay")
    expect(session.call("POST", "/api/v1/auth/admin-mfa/verify", {"code": codes[0]})[0], 422, "old_recovery_invalid")
    expect(session.call("POST", "/api/v1/auth/admin-mfa/verify", {"code": new_codes[0]})[0], 200, "recovery_login")
    expect(session.call("POST", "/api/v1/auth/logout", {})[0], 200, "third_logout")
    expect(session.login(account, password, admin=True)[0], 200, "fourth_admin_start")
    expect(session.call("POST", "/api/v1/auth/admin-mfa/verify", {"code": new_codes[0]})[0], 422, "recovery_replay")
    expect(session.call("POST", "/api/v1/auth/admin-mfa/verify", {"code": new_codes[1]})[0], 200, "session_a_login")
    other = qa.Session()
    expect(other.login(account, password, admin=True)[0], 200, "session_b_start")
    expect(other.call("POST", "/api/v1/auth/admin-mfa/verify", {"code": new_codes[2]})[0], 200, "session_b_login")
    expect(other.call("GET", "/api/v1/admin/dashboard-summary")[0], 200, "session_b_before_password_change")

    # Preserve the synthetic account's original hash outside logs and restore it after the test.
    js_gate = 'const h=db.adminCommand({hello:1});if(h.setName!=="impaexplore-rs"||h.me!=="127.0.0.1:27028"||!h.isWritablePrimary||db.getName()!=="impaexplore_qa")quit(2);'
    mongo_uri = qa.MONGO
    query = js_gate + 'const u=db.users.findOne({email:"qa71b-admin@example.test",role:"admin"});if(!u)quit(3);print(u.password);'
    original_hash = subprocess.run(["mongosh", mongo_uri, "--quiet", "--eval", query], capture_output=True, text=True, check=True).stdout.strip()
    if not original_hash.startswith("$2") and not original_hash.startswith("$argon2"):
        raise RuntimeError("unexpected QA password hash")
    try:
        replacement = "QaChange!2026" + uuid.uuid4().hex[:12]
        changed, _ = session.call("PUT", "/api/v1/auth/password", {
            "current_password": password, "password": replacement, "password_confirmation": replacement,
        })
        expect(changed, 200, "admin_password_change")
        expect(other.call("GET", "/api/v1/admin/dashboard-summary")[0], 403, "other_admin_session_revoked")
        results["password_change_revoked_other_session"] = True
    finally:
        qa.safety_gate()
        env = os.environ.copy()
        env["QA_ORIGINAL_HASH"] = original_hash
        restore = js_gate + 'const r=db.users.updateOne({email:"qa71b-admin@example.test",role:"admin"},{$set:{password:process.env.QA_ORIGINAL_HASH}});if(r.matchedCount!==1)quit(3);print("synthetic-password-restored");'
        subprocess.run(["mongosh", mongo_uri, "--quiet", "--eval", restore], env=env, capture_output=True, text=True, check=True)

    results.update({"totp_login": True, "totp_replay_rejected": True, "single_use_recovery": True})
    print(json.dumps(results))


if __name__ == "__main__":
    main()
