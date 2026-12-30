# Security policy

Do not publish tokens, logs with IP addresses, or working attack payloads in public issues. Use the repository’s **Security → Report a vulnerability** option when enabled, or contact the maintainer privately via their GitHub profile. Include the affected version and impact.

No game account or credentials are needed. Browser tokens are local capabilities. A person with the same browser profile can see its reports. Use a dedicated HTTPS origin; never allow third-party scripts on it. Do not log Authorization headers. The application stores a digest of the key and an ephemeral salted hash of the network, not the raw token or IP. Restarting resets volatile limits. Reverse proxies may have their own logs.

Community RRL changes go through source control and rebuilds; there is no API for executable scripts, custom file paths or arbitrary formulas. Treat any fork as untrusted code. CI uses pull_request, not pull_request_target. Review dependencies and workflow edits before merging. See [deployment boundaries](docs/DEPLOY.md).
