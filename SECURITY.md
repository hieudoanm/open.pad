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

OpenPad monitors multi-touch input on the trackpad — an input-event stream:

- the capture stream is processed in memory only and is never logged, stored or
  transmitted;
- the app requires macOS accessibility/input permissions explicitly granted by
  the user;
- volume/brightness control uses private system APIs — no other system state
  is touched;
- no network access at all.

## Sensitive areas

Extra review is required for changes involving:

- the multitouch FFI layer and contact-frame handling;
- any persistence of input-derived data (there should be none);
- CoreAudio/DisplayServices extern declarations;
- configuration file parsing.
