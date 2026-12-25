"""Local-only authenticated API smoke checks with disposable QA accounts.

Requires the Phase 7.1B loopback Siteverify mock and QA API/Vite pair. Prints only
statuses and roles; never prints passwords, cookies, CSRF or Turnstile tokens.
"""

import http.cookiejar
import json
import os
import subprocess
import uuid
from urllib.error import HTTPError
from urllib.request import HTTPCookieProcessor, Request, build_opener


BASE = "http://127.0.0.1:5184"
MONGO = "mongodb://127.0.0.1:27028/impaexplore_qa?replicaSet=impaexplore-rs&directConnection=true&serverSelectionTimeoutMS=3000"


def safety_gate():
    js = '''const h=db.adminCommand({hello:1});
    if(h.setName!=="impaexplore-rs"||h.me!=="127.0.0.1:27028"||!h.isWritablePrimary||db.getName()!=="impaexplore_qa") quit(2);
    if(db.guide_profiles.countDocuments({slug:"qa71b-approved-guide",approved:true,published:true})!==1) quit(3);'''
    subprocess.run(["mongosh", MONGO, "--quiet", "--eval", js], check=True, capture_output=True, timeout=8)


class Session:
    def __init__(self):
        self.opener = build_opener(HTTPCookieProcessor(http.cookiejar.CookieJar()))

    def call(self, method, path, body=None):
        headers = {"Accept": "application/json"}
        data = None
        if body is not None:
            with self.opener.open(Request(BASE + "/api/v1/auth/csrf", headers=headers), timeout=8) as response:
                csrf = json.load(response)["token"]
            headers.update({"Content-Type": "application/json", "X-CSRF-TOKEN": csrf})
            data = json.dumps(body).encode()
        request = Request(BASE + path, data=data, headers=headers, method=method)
        try:
            response = self.opener.open(request, timeout=12)
        except HTTPError as error:
            response = error
        raw = response.read()
        try:
            parsed = json.loads(raw)
        except (ValueError, UnicodeDecodeError):
            parsed = {}
        return response.status, parsed

    def login(self, email, password, admin=False):
        action = "admin_login" if admin else "login"
        path = "/api/v1/auth/admin-login" if admin else "/api/v1/auth/login"
        return self.call("POST", path, {"email": email, "password": password, "turnstile_token": f"qa:{action}:{uuid.uuid4()}"})


def main():
    safety_gate()
    password_file = "/private/tmp/impaexplore-qa-b-password"
    if os.stat(password_file).st_mode & 0o077:
        raise RuntimeError("QA password file must be private")
    with open(password_file) as file:
        password = file.read().strip()
    tourist_email = os.environ["QA_TOURIST_EMAIL"]
    if not tourist_email or "@" not in tourist_email:
        raise RuntimeError("QA_TOURIST_EMAIL must name a disposable QA account")

    cases = [
        ("tourist", tourist_email, False),
        ("approved_guide", "qa71b-approved@example.test", False),
        ("pending_applicant", "qa71b-pending@example.test", False),
        ("admin", "qa71b-admin@example.test", True),
        ("unverified", "qa71b-tourist@example.test", False),
        ("suspended", "qa71b-suspended@example.test", False),
    ]
    results = []
    sessions = {}
    for label, email, admin in cases:
        session = Session()
        status, body = session.login(email, password, admin)
        role = body.get("user", {}).get("role") if isinstance(body, dict) else None
        item = {"case": label, "login_status": status, "role": role}
        if status == 200:
            for target in ("tourist", "guide", "admin"):
                item[target + "_workspace"] = session.call("GET", f"/api/v1/workspaces/{target}")[0]
            item["me_before_logout"] = session.call("GET", "/api/v1/auth/me")[0]
            sessions[label] = session
        results.append(item)

    # Owner and role checks against the one synthetic browser-created booking.
    booking_id = os.environ["QA_BOOKING_ID"]
    if len(booking_id) != 24 or not all(c in "0123456789abcdef" for c in booking_id):
        raise RuntimeError("invalid synthetic booking id")
    if "pending_applicant" in sessions:
        s = sessions["pending_applicant"]
        results.append({"case": "other_tourist_booking", "read_status": s.call("GET", "/api/v1/tourist/bookings")[0], "cancel_status": s.call("POST", f"/api/v1/tourist/bookings/{booking_id}/cancel", {"reason": "QA other user"})[0]})
    if "tourist" in sessions:
        s = sessions["tourist"]
        results.append({"case": "tourist_guide_action", "status": s.call("POST", f"/api/v1/guide/bookings/{booking_id}/accept", {"reason": ""})[0]})
    if "approved_guide" in sessions:
        s = sessions["approved_guide"]
        results.append({"case": "guide_admin_api", "status": s.call("GET", "/api/v1/admin/dashboard-summary")[0]})
    guest = Session()
    results.append({"case": "guest_admin_api", "status": guest.call("GET", "/api/v1/admin/dashboard-summary")[0]})
    for label, session in sessions.items():
        results.append({"case": label + "_logout", "logout_status": session.call("POST", "/api/v1/auth/logout", {})[0], "me_after_logout": session.call("GET", "/api/v1/auth/me")[0]})
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
