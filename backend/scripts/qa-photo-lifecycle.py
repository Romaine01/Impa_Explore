"""Opt-in, destructive only to the disposable QA Tourist profile photo."""

import importlib.util
import json
import os
from pathlib import Path
import struct
import uuid
import zlib
from urllib.error import HTTPError
from urllib.request import Request


HELPER = Path(__file__).with_name("qa-auth-api-smoke.py")
spec = importlib.util.spec_from_file_location("qa_auth", HELPER)
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)


def png(rgb):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(b"\x00" + bytes(rgb)))
        + chunk(b"IEND", b"")
    )


def upload(session, contents, filename):
    _, csrf_body = session.call("GET", "/api/v1/auth/csrf")
    token = csrf_body["token"]
    boundary = "qa" + uuid.uuid4().hex
    data = (
        f"--{boundary}\r\nContent-Disposition: form-data; name=\"photo\"; filename=\"{filename}\"\r\n"
        "Content-Type: image/png\r\n\r\n"
    ).encode() + contents + f"\r\n--{boundary}--\r\n".encode()
    request = Request(
        qa.BASE + "/api/v1/profile-photo",
        data=data,
        headers={"Accept": "application/json", "Content-Type": f"multipart/form-data; boundary={boundary}", "X-CSRF-TOKEN": token},
        method="POST",
    )
    try:
        response = session.opener.open(request, timeout=15)
    except HTTPError as error:
        response = error
    try:
        body = json.load(response)
    except ValueError:
        body = {}
    return response.status, body


def stored(url):
    prefix = "/api/v1/media/"
    if not url.startswith(prefix):
        raise RuntimeError("QA photo is not in local media storage")
    relative = url[len(prefix):]
    if not relative.startswith("uploads/profiles/") or ".." in relative:
        raise RuntimeError("QA photo storage path is outside profiles")
    return Path(__file__).resolve().parents[1] / "storage" / "app" / "private" / relative


def main():
    qa.safety_gate()
    password_file = Path("/private/tmp/impaexplore-qa-b-password")
    if password_file.stat().st_mode & 0o077:
        raise RuntimeError("QA password file must be private")
    tourist = qa.Session()
    login_status, _ = tourist.login(os.environ["QA_TOURIST_EMAIL"], password_file.read_text().strip())
    if login_status != 200:
        raise RuntimeError(f"Tourist login failed: {login_status}")
    before_status, before = tourist.call("GET", "/api/v1/profile-photo")
    if before_status != 200 or before.get("url"):
        raise RuntimeError("QA Tourist already has a photo; refusing replacement")

    first_status, first = upload(tourist, png((20, 100, 30)), "qa-first.png")
    first_url = first.get("url", "")
    if first_status != 200:
        print(json.dumps({"valid_png_status": first_status, "response_fields": list(first)}))
        return
    first_path = stored(first_url)
    first_existed = first_path.is_file()
    bad_status, _ = upload(tourist, b"not an image", "qa-invalid.png")
    huge_status, _ = upload(tourist, png((20, 100, 30)) + b"x" * (5 * 1024 * 1024), "qa-oversize.png")
    unchanged_status, unchanged = tourist.call("GET", "/api/v1/profile-photo")
    second_status, second = upload(tourist, png((120, 20, 30)), "qa-second.png")
    second_url = second.get("url", "")
    second_path = stored(second_url) if second_status == 200 else None
    second_existed = second_path.is_file() if second_path else False
    first_removed_after_replace = not first_path.exists()
    admin = qa.Session()
    admin_status, _ = admin.login("qa71b-admin@example.test", password_file.read_text().strip(), admin=True)
    admin_upload_status, _ = upload(admin, png((1, 2, 3)), "qa-admin.png") if admin_status == 200 else (None, {})
    delete_status, _ = tourist.call("DELETE", "/api/v1/profile-photo", {})
    after_status, after = tourist.call("GET", "/api/v1/profile-photo")
    print(json.dumps({
        "valid_png_status": first_status,
        "first_file_existed": first_existed,
        "invalid_signature_status": bad_status,
        "oversize_status": huge_status,
        "failed_replacement_kept_url": unchanged_status == 200 and unchanged.get("url") == first_url,
        "valid_replacement_status": second_status,
        "new_file_exists_before_delete": second_existed,
        "old_file_removed_after_replace": first_removed_after_replace,
        "admin_upload_status": admin_upload_status,
        "authorized_delete_status": delete_status,
        "post_delete_status": after_status,
        "post_delete_url_empty": after.get("url") is None,
        "new_file_removed_after_delete": second_path is not None and not second_path.exists(),
    }, indent=2))


if __name__ == "__main__":
    main()
