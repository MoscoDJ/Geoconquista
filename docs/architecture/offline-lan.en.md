# Local network and no-Internet mode

> This is the English translation of [offline-lan.md](offline-lan.md). The Spanish version is canonical: if they differ, the Spanish version prevails (D-29).

| Field | Value |
|---|---|
| ID | FS-014 |
| Status | **`APROBADO`** by the creator, 2026-12-17 (G3, D-42) |
| Date | 2026-12-17 |
| Sources | D-34 (network modes); startup plan DEC-08 and AC-NET-01; S1 and S3 results (ADR-001) |
| Approval | Creator, 2026-12-17 (G3, D-42) |

## 1. Principle

**The game never needs the Internet.** The only thing that matters is that the board, the console and the phones reach the host over the local network. The network modes solve how that is achieved in each place.

## 2. Network modes (D-34)

| Mode | Game network | Internet for the players | What the host does | Slice |
|---|---|---|---|---|
| **1. Home network** | The venue's Wi-Fi | The venue's | Joins that network by Wi-Fi or cable | ✅ E5 |
| **2. Pi hotspot** | The Pi's Wi-Fi network | The one that reaches the Pi through **Ethernet** | Creates its network and shares the Internet from the cable | E6 |
| **3. Offline** | The Pi's Wi-Fi network | None | Creates its network and answers the connectivity checks (§4) | ✅ E5 |

Modes 2 and 3 are only offered on a host that can create a Wi-Fi network (the Pi). On a laptop, mode 1 is used.

## 3. How devices join

- **Main QR:** `http://<IP del host>:<puerto>/jugador?sala=<código>`. It uses the numeric IP, without depending on DNS or mDNS.
- **Fallback:** typing the address that the board shows.
- **In modes 2 and 3**, the board also shows a **Wi-Fi network QR** (format `WIFI:T:WPA;S:<nombre>;P:<contraseña>;;`), which Android and iOS understand without typing the password. That one is scanned first, then the game one.
- **Default port:** 8642, configurable.

## 4. The problem of Android without Internet

S3 showed that **Android abandons a Wi-Fi network without Internet** if it has mobile data, and then it does not reach the host. iOS and the tablet without data did stay.

**Solution in mode 3:** the host is the DHCP and DNS server of its own network, and **itself answers** the systems' connectivity checks, so that they consider the Wi-Fi valid:

| System | Check | Host response |
|---|---|---|
| Android | `connectivitycheck.gstatic.com/generate_204`, `www.google.com/gen_204`, `clients3.google.com/generate_204` | `204 No Content` |
| iOS and macOS | `captive.apple.com/hotspot-detect.html` | The “Success” page that Apple expects |
| Windows | `www.msftconnecttest.com/connecttest.txt` | `Microsoft Connect Test` |

Any other name resolves to the host's IP and leads nowhere. **A consequence that has to be explained to the players in the lobby:** while they are on the game network in mode 3, their other apps (messages, notifications) will not have Internet.

**Fallback**, if a phone switches to mobile data anyway: the lobby shows how to keep the Wi-Fi on Android (accept “Keep connection” or turn off mobile data during the game).

## 5. Host firewall

S1 showed that a firewall with incoming traffic blocked (for example `ufw`) prevents reaching the host. The installation (FS-015) opens the port only to the local network, and the host checks on startup whether the port is reachable and shows it on the board if it is not.

## 6. Host settings (D-34 proposal)

- They are opened from the **paired console** and only outside a game (FS-011, AC-011.7).
- They allow: choosing the mode; searching for Wi-Fi networks and connecting (mode 1); setting the name and password of the host's own network (modes 2 and 3).
- The host applies the configuration through **NetworkManager**, the network manager of Raspberry Pi OS.
- **First boot:** if the Pi knows no network and has no cable with Internet, it boots in **mode 3** with a factory name and password that the TV shows. The tablet joins that network and the rest is configured from the console. If it detects a cable with Internet, it offers mode 2.
- If the tablet loses the connection when the mode changes (for example, when going from the Pi's network to the home one), the TV shows the new QR and address.

## 7. What is validated at G2b (ADR-002)

- Mode 3 on the Pi 5: the Pixel, which failed in S3, stays on the Wi-Fi and reaches the host.
- Mode 2: Internet shared from the cable to the players.
- Host settings from the tablet, including the first boot.
- 8 devices at once (6 phones, the tablet and a margin) stable for 2 hours.

## 8. Acceptance criteria

- **AC-014.1** (formerly AC-NET-01): with the Internet connection and external DNS blocked, a game is created, played, saved and resumed without any request to external domains, checked with the browser's network capture.
- **AC-014.2:** in mode 3, an Android device with mobile data on stays on the Pi's Wi-Fi and keeps the game.
- **AC-014.3:** in modes 2 and 3, the Wi-Fi network QR connects an Android device and an iPhone without typing the password.
- **AC-014.4:** if the host's port is not reachable from the local network, the board indicates it.
- **AC-014.5:** on the first boot with no known networks, the Pi offers mode 3 and the tablet can configure it from the console.
