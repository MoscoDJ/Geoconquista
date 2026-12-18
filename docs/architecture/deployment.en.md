# Deployment

> This is the English translation of [deployment.md](deployment.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-015 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | ADR-001 (approved); D-32 (Pi 5 with SSD); D-34; startup plan DEC-05 and E7 |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. What is distributed

| Piece | Format | Platforms |
|---|---|---|
| **Host** | A single executable, with the screens, the content and SQLite inside | Linux x86_64 and 64-bit Linux ARM (64-bit Raspberry Pi OS). Windows and macOS are not promised until they are validated |
| **Console app** | Android APK | Android 8 or later; Android is the main platform (D-03). iPad, later |
| **Image for the Pi** (proposal, E7) | Raspberry Pi OS with the host, the kiosk and the network already configured | Pi 5 (reference, D-32) |

## 2. The host

- **Service:** the host runs as a `systemd` service: it starts with the machine and restarts on its own if it fails.
- **Data folder:** the database and the settings live in a folder that belongs to the service user (for example, `/var/lib/geoconquista`). It is kept when updating.
- **Port:** 8642 by default, configurable.
- **Firewall:** the installation opens the port only to the local network (FS-014 §5).
- **Board:** on the Pi, the system starts Chromium in kiosk mode pointing to `http://127.0.0.1:8642/tablero`, with no screensaver or sleep. The details (Wayland or `labwc`, *wake lock*, performance) are set in ADR-002 with S2.

## 3. Versions

- **Product version:** semantic versioning (`MAYOR.MENOR.PARCHE`).
- **Protocol version:** independent. The tablet app checks that it matches the host's (FS-012 §2).
- **Rules and content versions:** they are stored with each game (FS-013).
- **Updating the host:** the executable is replaced and the service is restarted; the data folder is not touched. A game saved with earlier rules is rejected or migrated (FS-013 §3).

## 4. The console app

- **Development:** debug APK, installed over USB (S1).
- **Publication** (E7): signed APK in the GitHub *releases*, and later Google Play.
- **Signing:** the version that is delivered is signed with the project's own release key, stored outside the repository. Where it is stored and who keeps it is decided before E7.

## 5. Installation guide (E7)

E7 exit criterion: a clean installation on the Pi following **only** the guide. It must cover the executable, the service, the kiosk, the firewall, the network modes and the tablet app.

## 6. Acceptance criteria

- **AC-015.1:** the host starts as a service after the Pi is switched on, and the board appears full screen without intervention.
- **AC-015.2:** after a process failure, the service restarts it and the screens reconnect on their own.
- **AC-015.3:** updating the executable keeps the saved games.
- **AC-015.4:** the 64-bit ARM executable works on the Pi 5 with 64-bit Raspberry Pi OS.
