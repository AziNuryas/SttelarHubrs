#!/usr/bin/env python3
"""E2E StellarHub 2.0 — sosial + observasi + favorit/search + keamanan tepi.

Jalankan melawan server yang sudah hidup dengan DB berisi dua user uji.
Lihat tests/README.md untuk stack docker-nya.

Env:
  E2E_BASE          default http://127.0.0.1:18081
  E2E_JWT_SECRET    default test-secret-hs (HS256 untuk server uji lokal)
  E2E_USER_A / E2E_USER_B   UUID user uji (default 111.../222...)
"""
import base64
import hashlib
import hmac
import json
import os
import sys
import time
import urllib.error
import urllib.request

BASE = os.environ.get("E2E_BASE", "http://127.0.0.1:18081")
SECRET = os.environ.get("E2E_JWT_SECRET", "test-secret-hs").encode()
A = os.environ.get("E2E_USER_A", "11111111-1111-1111-1111-111111111111")
B = os.environ.get("E2E_USER_B", "22222222-2222-2222-2222-222222222222")


def b64(obj):
    raw = json.dumps(obj, separators=(",", ":")).encode()
    return base64.urlsafe_b64encode(raw).rstrip(b"=").decode()


def mint(sub, email):
    head = b64({"alg": "HS256", "typ": "JWT"})
    body = b64({"sub": sub, "email": email, "role": "authenticated",
                "aud": "authenticated", "exp": int(time.time()) + 3600})
    sig = hmac.new(SECRET, f"{head}.{body}".encode(), hashlib.sha256).digest()
    return f"{head}.{body}." + base64.urlsafe_b64encode(sig).rstrip(b"=").decode()


TA, TB = mint(A, "a@test.id"), mint(B, "b@test.id")
passed = 0


def call(method, path, token=None, payload=None, raw=None, ctype=None, headers=None):
    req = urllib.request.Request(BASE + path, method=method)
    data = raw
    if payload is not None:
        data = json.dumps(payload).encode()
        req.add_header("Content-Type", "application/json")
    if ctype:
        req.add_header("Content-Type", ctype)
    if token:
        req.add_header("Authorization", f"Bearer {token}")
    for k, v in (headers or {}).items():
        req.add_header(k, v)
    try:
        with urllib.request.urlopen(req, data=data, timeout=15) as res:
            body = res.read()
            return res.status, (json.loads(body or b"null"), res.headers)
    except urllib.error.HTTPError as e:
        raw_text = e.read().decode()
        try:
            return e.code, (json.loads(raw_text), e.headers)
        except Exception:
            return e.code, ({"raw": raw_text}, e.headers)


def check(name, cond, extra=""):
    global passed
    print(("PASS " if cond else "FAIL ") + name + (f" {extra}" if extra and not cond else ""))
    if not cond:
        sys.exit(1)
    passed += 1


def section(name):
    print(f"\n== {name} ==")


# ── Keamanan tepi ──────────────────────────────────────────────────────────
section("keamanan tepi")
s, (body, hdrs) = call("OPTIONS", "/api/feed", headers={
    "Origin": "http://localhost:8081",
    "Access-Control-Request-Method": "GET",
    "Access-Control-Request-Headers": "authorization",
})
check("CORS preflight origin terkonfigurasi",
      s == 200 and hdrs.get("Access-Control-Allow-Origin") == "http://localhost:8081",
      f"{s} {dict(hdrs)}")
s, _ = call("GET", "/api/feed")
check("feed tanpa token = 401", s == 401, f"status={s}")

# ── Sosial ─────────────────────────────────────────────────────────────────
section("sosial")
s, (post, _) = call("POST", "/api/feed", TA, {"content": "Halo #astronomy dari A"})
check("create post = 201", s == 201, f"{s} {post}")
post_id = post["id"]

s, (feed, _) = call("GET", "/api/feed", TB)
check("feed B melihat post A", s == 200 and any(p["id"] == post_id for p in feed), f"{s}")
check("liked_by_me awal false",
      [p for p in feed if p["id"] == post_id][0]["liked_by_me"] is False)

s, (r, _) = call("POST", f"/api/posts/{post_id}/like", TB)
check("like pertama", s == 200 and r["liked"] is True and r["like_count"] == 1, f"{s} {r}")
s, (r, _) = call("POST", f"/api/posts/{post_id}/like", TB)
check("unlike", s == 200 and r["liked"] is False and r["like_count"] == 0, f"{s} {r}")
s, (r, _) = call("POST", f"/api/posts/{post_id}/like", TB)
check("like lagi", s == 200 and r["liked"] is True, f"{s} {r}")

s, (comment, _) = call("POST", f"/api/posts/{post_id}/comments", TB, {"content": "keren sekali"})
check("create comment = 201", s == 201, f"{s} {comment}")
s, (comments, _) = call("GET", f"/api/posts/{post_id}/comments", TA)
check("list comments", s == 200 and len(comments) == 1, f"{s} {comments}")

s, (r, _) = call("POST", f"/api/users/{A}/follow", TB)
check("follow A oleh B", s == 200 and r["following"] is True, f"{s} {r}")
s, _ = call("POST", f"/api/users/{A}/follow", TA)
check("follow diri = 400", s == 400, f"{s}")

s, (notifs, _) = call("GET", "/api/notifications", TA)
types = sorted(n["type"] for n in notifs)
check("notifikasi like+comment+follow",
      s == 200 and set(types) == {"comment", "follow", "like"} and len(types) >= 3,
      f"{s} {types}")
s, (r, _) = call("POST", "/api/notifications/read-all", TA)
check("read-all", s == 200 and r["updated"] >= 3, f"{s} {r}")

s, (r, _) = call("POST", f"/api/bookmarks/{post_id}", TB)
check("bookmark oleh B", s == 200 and r["bookmarked"] is True, f"{s} {r}")

s, (prof, _) = call("GET", "/api/profile/a")
check("profil publik + followers=1",
      s == 200 and prof.get("profile", {}).get("id") == A
      and prof.get("stats", {}).get("followers") == 1, f"{s} {str(prof)[:160]}")

s, _ = call("DELETE", f"/api/posts/{post_id}", TB)
check("hapus post orang lain = 404", s == 404, f"{s}")

# ── Observasi ──────────────────────────────────────────────────────────────
section("observasi")
obs = {
    "object_name": "Saturnus", "observed_at": "2026-08-12T19:30:00Z",
    "latitude": -1.5, "longitude": 113.5, "share_exact_location": False,
    "bortle_scale": 3, "private_notes": "RAHASIA pribadi",
    "shared_notes": "Cincin terlihat jelas", "location_name": "Kalteng",
}
s, (created, _) = call("POST", "/api/observations", TA, obs)
check("create observation = 201", s == 201, f"{s} {created}")
oid = created["id"]
check("visibility private", created["visibility"] == "private")

s, _ = call("POST", "/api/observations", TA, dict(obs, longitude=None))
check("lat tanpa lon = 400", s == 400, f"{s}")
s, _ = call("GET", f"/api/observations/{oid}", TB)
check("get own oleh B = 404", s == 404, f"{s}")
s, _ = call("GET", f"/api/observations/shared/{oid}")
check("shared sebelum share = 404", s == 404, f"{s}")

s, (updated, _) = call("PUT", f"/api/observations/{oid}", TA,
                       dict(obs, object_name="Saturnus (revisi)"))
check("update sebelum share = 200", s == 200 and updated["object_name"] == "Saturnus (revisi)",
      f"{s} {updated}")

s, (shared, _) = call("POST", f"/api/observations/{oid}/share", TA)
check("share = 200 + post_id", s == 200 and bool(shared.get("post_id")), f"{s} {shared}")

s, (pub, _) = call("GET", f"/api/observations/shared/{oid}")
check("shared publik tersanitasi",
      s == 200 and pub["latitude"] is None and "private_notes" not in pub
      and pub["shared_notes"] == "Cincin terlihat jelas", f"{s} {pub}")

s, _ = call("PUT", f"/api/observations/{oid}", TA, dict(obs, object_name="X"))
check("update saat ter-share = 400", s == 400, f"{s}")

s, (found, _) = call("GET", "/api/search?q=saturnus", TB)
check("search saturnus menemukan observasi ter-share",
      s == 200 and any(o["id"] == oid for o in found.get("observations", [])),
      f"{s}")

s, _ = call("POST", f"/api/observations/{oid}/unshare", TA)
check("unshare = 200", s == 200, f"{s}")
s, _ = call("GET", f"/api/observations/shared/{oid}")
check("shared sesudah unshare = 404", s == 404, f"{s}")

# ── Favorit + search ───────────────────────────────────────────────────────
section("favorit & search")
s, _ = call("GET", "/api/nasa/favorites")
check("favorites tanpa token = 401", s == 401, f"{s}")
s, (r, _) = call("POST", "/api/nasa/favorites", TA,
                 {"nasa_id": "apod:2026-01-01", "title": "Nebula",
                  "image": "https://example.com/n.jpg"})
check("favorit on", s == 200 and r["favorited"] is True, f"{s} {r}")
s, (favs, _) = call("GET", "/api/nasa/favorites", TA)
check("list favorit", s == 200 and any(f["nasa_id"] == "apod:2026-01-01" for f in favs),
      f"{s} {favs}")

s, (found, _) = call("GET", "/api/search?q=astronomy", TB)
check("search astronomy menemukan post sosial",
      s == 200 and any(p["id"] == post_id for p in found.get("posts", [])),
      f"{s}")
s, _ = call("GET", "/api/search?q=x", TB)
check("search q pendek = 400", s == 400, f"{s}")
s, _ = call("GET", "/api/search?q=%25", TB)  # q = "%" (wildcard)
check("search wildcard % tidak lolos sebagai q valid", s == 400, f"{s}")

# ── Settings & upload ──────────────────────────────────────────────────────
section("settings & upload")
s, (prefs, _) = call("PUT", "/api/settings/preferences", TA,
                     {"theme": "light", "notif_nasa_updates": False})
check("put preferences", s == 200 and prefs["theme"] == "light", f"{s} {prefs}")
s, (r, _) = call("POST", f"/api/blocked/{A}", TB)
check("B blokir A", s == 200 and r["blocked"] is True, f"{s} {r}")
s, (r, _) = call("DELETE", f"/api/blocked/{A}", TB)
check("unblock A", s == 200 and r["blocked"] is False, f"{s} {r}")


def multipart(data_bytes):
    boundary = "----testboundary1234"
    body = (f"--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; "
            f"filename=\"x.png\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            ).encode() + data_bytes + f"\r\n--{boundary}--\r\n".encode()
    return body, f"multipart/form-data; boundary={boundary}"


body, ctype = multipart(b"\x89PNG\r\n\x1a\n" + b"\x00" * 64)
s, _ = call("POST", "/api/uploads/images", TA, raw=body, ctype=ctype)
check("upload PNG tanpa storage config = 503", s == 503, f"{s}")
body, ctype = multipart(b"bukan gambar sama sekali")
s, _ = call("POST", "/api/uploads/images", TA, raw=body, ctype=ctype)
check("upload non-gambar = 400", s == 400, f"{s}")
body, ctype = multipart(b"\x89PNG\r\n\x1a\n" + b"\x00" * (6 * 1024 * 1024))
try:
    s, _ = call("POST", "/api/uploads/images", TA, raw=body, ctype=ctype)
    rejected = s == 413
except (BrokenPipeError, urllib.error.URLError):
    # Body limit menolak di tengah upload -> koneksi diputus klien.
    rejected = True
check("upload >6MB ditolak body limit = 413", rejected)

s, (r, _) = call("DELETE", f"/api/posts/{post_id}", TA)
check("hapus post sendiri = 200", s == 200 and r["deleted"] is True, f"{s} {r}")

print(f"\nALL E2E PASS ({passed} assertions)")
