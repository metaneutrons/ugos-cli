# UGOS API Authentication

## Overview

UGOS (UGREEN NAS OS) uses a multi-step authentication flow combining RSA encryption and session tokens.

## Auth Flow

### Step 1: Obtain RSA Public Key

```
POST /ugreen/v1/verify/check
Content-Type: application/json

{"username": "<username>"}
```

**Response**: HTTP 200 with `x-rsa-token` header containing a base64-encoded PEM RSA public key.

### Step 2: Encrypt Password

Encrypt the plaintext password using the RSA public key with **PKCS1v1.5** padding. Base64-encode the ciphertext.

### Step 3: Login

```
POST /ugreen/v1/verify/login
Content-Type: application/json

{
  "username": "<username>",
  "password": "<base64-rsa-encrypted-password>",
  "keepalive": true,
  "otp": true,
  "is_simple": false
}
```

**Response**:
```json
{
  "code": 200,
  "msg": "success",
  "data": {
    "auth_type": "header",
    "token": "<session-token>",
    "static_token": "<static-token>",
    "uid": 1000,
    "username": "fabian",
    "role": "admin",
    "model": "DXP480T Plus",
    "nas_name": "nas1",
    "system_version": "1.14.1.0107",
    "public_key": "<base64-pem>",
    "http_port": 9999,
    "https_port": 9443,
    ...
  }
}
```

**Set-Cookie**: `token=<url-encoded-token>; Path=/; HttpOnly; SameSite=Strict`

When the account has two-factor authentication enabled, the same request returns `200` with `enable_otp: true`, a `token_id` and no `token`. The token is issued by the next step. `otp: false` on such an account is rejected with code 9406 ("client is not compatible with the firmware"), which names the firmware instead of the second factor.

### Step 3b: Authenticator code

Only authenticator apps (`type: 1`) are supported.

```
POST /ugreen/v1/verify/code/login
Content-Type: application/json

{
  "code": "<6-digit code>",
  "type": 1,
  "token_id": "<token_id from the login response>",
  "trust": false,
  "trust_info": {"client_type": "web", "system": "ugos-cli", "dev_name": "ugos-cli"}
}
```

`trust: false` is deliberate: the client does not register itself as a trusted device. This body follows the web client's `twoFAVerify` call and was confirmed against a NAS (UGOS 1.21) on 9 December 2026: an account with a second factor logged in with a code made from its secret, and the session was reused from the cache afterwards. The code comes from `Credentials`. The CLI fills that from `UGOS_OTP` (or `--otp`, one shot) or from `UGOS_OTP_SECRET` (TOTP secret: base32, or an `otpauth://totp/` URI). The secret is an environment variable only, not a flag, because a flag would show up in `ps` and the shell history. HMAC-SHA1, 6 digits and a 30 second step are the defaults; the URI's `digits` and `period` are used when it has them. A fresh code is generated from the secret on every login, so re-authentication after the session expires still works. The one-shot code does not.

If this response has no `public_key`, the key from the password login is kept. Losing it would make the next encrypted call log in again.

With the password and the secret on one machine, the second factor no longer protects that machine against whoever controls it. It still protects against a leaked password, which is the usual case for a service account. It is also stronger than a trusted device, which can be revoked on the NAS. UGOS shows the secret only once, as a QR code when two-factor authentication is enabled.

### Step 4: Authenticated Requests

All subsequent API calls require **both**:
1. The session cookie (set automatically by cookie jar)
2. The token as a URL query parameter: `?token=<token>`

The `auth_type` field in the login response indicates the token delivery method. Despite `auth_type: "header"`, the KVM app requires `?token=` as a URL parameter (combined with cookies).

### The token in a query parameter has a cost

Because the token travels in the URL, anything that reports a URL reports a
live credential — and transport errors quote the URL they failed on. Tokens
stay valid for 25 minutes, and error text is routinely pasted into bug
reports, so the client replaces the values of `token`, `password` and
`passwd` with `REDACTED` before an error is rendered. The URL of the
underlying transport error is dropped as well, since error reporters print
the `source()` chain and would otherwise show the unredacted original one
line further down.

The path survives redaction, because knowing which endpoint failed is the
useful part of the message.

## Reference Implementation (Python)

This working code was used to validate the auth flow against nas1 (DXP480T Plus, UGOS 1.14.1.0107):

```python
import urllib.request, ssl, json, base64, subprocess, http.cookiejar

ctx = ssl.create_default_context()
ctx.check_hostname = False
ctx.verify_mode = ssl.CERT_NONE
BASE = "https://192.168.1.10:9443/ugreen/v1"

cj = http.cookiejar.CookieJar()
opener = urllib.request.build_opener(
    urllib.request.HTTPCookieProcessor(cj),
    urllib.request.HTTPSHandler(context=ctx))

# Step 1: POST /verify/check with username → get RSA public key from x-rsa-token header
resp = opener.open(urllib.request.Request(
    f"{BASE}/verify/check",
    data=json.dumps({"username": "fabian"}).encode(),
    headers={"Content-Type": "application/json"}))
rsa_b64 = resp.headers.get("x-rsa-token")       # base64-encoded PEM
pem = base64.b64decode(rsa_b64).decode()          # "-----BEGIN RSA PUBLIC KEY-----\n..."

# Step 2: RSA-encrypt password with PKCS1v1.5 padding
with open("/tmp/ugos_pub.pem", "w") as f:
    f.write(pem)
ciphertext = subprocess.check_output([
    "openssl", "pkeyutl", "-encrypt",
    "-pubin", "-inkey", "/tmp/ugos_pub.pem",
    "-pkeyopt", "rsa_padding_mode:pkcs1"           # PKCS1v1.5, NOT OAEP
], input=b"the-password")
encrypted_password = base64.b64encode(ciphertext).decode()

# Step 3: POST /verify/login with encrypted password → get token + cookies
resp2 = opener.open(urllib.request.Request(
    f"{BASE}/verify/login",
    data=json.dumps({
        "username": "fabian",
        "password": encrypted_password,
        "keepalive": True,
        "otp": True,
        "is_simple": False
    }).encode(),
    headers={"Content-Type": "application/json"}))
login = json.loads(resp2.read())
token = login["data"]["token"]                     # e.g. "E430830B3EDA4A8C..."
# Cookies are now in the cookie jar (token=...; token_uid=...)

# Step 4: Authenticated API call — cookies + ?token= URL parameter
r = opener.open(f"{BASE}/kvm/manager/ShowLocalVirtualList?token={token}")
vms = json.loads(r.read())
# {"code": 200, "data": {"result": [...]}}
```

### Key Details

- **RSA padding**: PKCS1v1.5 (`rsa_padding_mode:pkcs1`). OAEP does NOT work.
- **PEM format**: The `x-rsa-token` header decodes to a standard PEM with `-----BEGIN RSA PUBLIC KEY-----`.
- **Token delivery**: Despite `auth_type: "header"` in the login response, the KVM app requires `?token=` as a URL query parameter. The `X-Ugreen-Token` header alone does NOT work.
- **Cookies required**: The `Set-Cookie` from login (`token=...; token_uid=...`) must be sent alongside the `?token=` parameter. Both are needed.
- **GET for mutations**: UGOS uses GET for destructive operations (PowerOn, Shutdown, Delete). Parameters go in the query string.

## Session Management

- Tokens expire after inactivity (exact timeout unknown, likely 30min)
- `keepalive: true` extends session lifetime
- Heartbeat: `GET /ugreen/v1/verify/heartbeat`
- Logout: `POST /ugreen/v1/verify/logout`

## API Base URL

```
https://<nas-ip>:9443/ugreen/v1/
```

Port 9443 is HTTPS, port 9999 is HTTP.

## Error Codes

| Code | Meaning |
|------|---------|
| 200 | Success |
| 1003 | Incorrect account or password |
| 1005 | Parameter error |
| 1024 | Login expired / invalid token |
| 3004 | VM operation failed (e.g. shutdown on stopped VM) |
| 9404 | App not found (service not installed) |
| 9405 | App service error |

## Response Envelope

Every UGOS API response has this outer shape:

```json
{"code": 200, "msg": "success", "data": <T>, "time": 0.006}
```

The `data` field is polymorphic. Observed shapes:

| Shape | Example | Used by |
|-------|---------|---------|
| `{result: [...]}` | Array of items | All list endpoints |
| `{result: {...}}` | Single object | GetNetworkByName, ShowLocalVirtualMachine |
| `{result: "successful"}` | Bare string | PowerOn, Shutdown, Reboot, ForcedShutdown, ForcedRestart, Delete |
| `{result: false}` | Bare bool | CheckImageName |
| `{memoryStatus: 0}` | Ad-hoc fields (no `result` key) | CheckResource |
| `{}` | Empty object | Error responses, some edge cases |

### Rust modeling suggestion

```rust
/// Raw API envelope. Deserialize `data` as `serde_json::Value` first,
/// then parse into the expected type per-endpoint.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiResponse<T> {
    code: i32,
    msg: String,
    data: T,
    time: f64,
}

/// For endpoints returning {result: T}
#[derive(Deserialize)]
struct ResultWrapper<T> {
    result: T,
}

// Usage:
// List:     ApiResponse<ResultWrapper<Vec<VmSummary>>>
// Detail:   ApiResponse<ResultWrapper<VmDetail>>  (ShowLocalVirtualMachine wraps in result too? — no, it doesn't)
// Action:   ApiResponse<ResultWrapper<String>>     where result == "successful"
// Check:    ApiResponse<ResultWrapper<bool>>
// Adhoc:    ApiResponse<CheckResourceData>         with custom struct
// Empty:    ApiResponse<serde_json::Value>         and ignore data
```

**Important**: `ShowLocalVirtualMachine` does NOT use `result` — its data is
the `VmDetail` directly under `data`. Most other endpoints use `{result: T}`.
Verify each endpoint individually.

