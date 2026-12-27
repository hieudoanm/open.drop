# 03 — User stories

## Desktop to phone

As a macOS/Windows/Linux user, I drag a PDF onto OpenDrop. The app copies it
into the shared folder, starts sharing and shows a QR code. I scan the code
with my iPhone and download the PDF in Safari.

## Phone to desktop

As an Android user, I scan the OpenDrop QR code, tap Upload in the browser UI
and choose photos. They are written directly into the shared folder on my
computer without a cloud account.

## Computer to computer

As a Linux user, I run `open-drop-server --dir ./out`. Another computer on the
same network opens the printed URL and downloads build artifacts through a
browser.

## Read-only distribution

As a presenter, I enable read-only mode before sharing a folder. People in the
room can download the files but cannot upload, delete or reorganize them.

## Privacy-sensitive user

As a user on a trusted home network, I want files to stay on my LAN. I can
inspect the small HTTP API, use a random pairing token and stop sharing when
finished.
