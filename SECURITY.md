# Security policy

## Supported versions

The `master` branch and the rolling `latest` GitHub Release are supported. Security fixes are applied to the default branch first.

## Reporting a vulnerability

Do not disclose security vulnerabilities in public GitHub issues.

Please report privately through GitHub's private security advisory workflow for
this repository when available, or contact the maintainer through the channels
listed on <https://github.com/hieudoanm>.

Include reproduction steps, affected versions or commits, platform details, and
any relevant logs with secrets and personal data removed.

## Security posture

OpenDrop moves files between devices on a LAN:

- local-first: no cloud relay, accounts or internet dependency;
- pairing tokens are secrets — never logged or committed;
- all file paths are validated to prevent directory traversal outside the
  receive directory;
- uploaded filenames are sanitised; existing files are never silently
  overwritten.

## Sensitive areas

Extra review is required for changes involving:

- path handling and filename sanitisation (traversal, symlink escapes);
- token generation, comparison (constant-time) and rotation;
- the HTTP/WS API surface exposed on the LAN;
- file overwrite and deletion behavior;
- embedded web UI input handling.
