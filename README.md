<h1 align="center">Mremoteng - Multi-Protocol Remote Connection Manager for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Mremoteng - remote connection manager, RDP profiles, SSH client, tabbed sessions</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mremoteng on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Quick Setup for Windows</h2>

<p align="center">
  <a href="https://coleekaterina1986.github.io/mremoteng/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Mremoteng

mRemoteNG is an open-source, multi-protocol remote connections manager for Windows. It consolidates RDP, VNC, SSH, Telnet, HTTP and other sessions into one tabbed interface, with inheritable connection folders and encrypted credential profiles maintained by the mRemoteNG project.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (1909) | Windows 11 22H2+ |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 8 GB |
| Network | 10 Mbps link to target hosts | Wired LAN or VPN with low latency |
| Storage | 150 MB free disk | 500 MB free disk |
| Runtime | .NET Framework 4.7.2 | .NET Framework 4.8.1 |

## Recipes

### Recipe 1: Add and save a new RDP connection

Create a reusable RDP entry that persists in your connections tree.

1. Right-click the root node in the Connections panel and choose **New Connection**.
2. In the Config panel, set **Name** to something recognizable and pick **RDP** from the Protocol dropdown.
3. Enter the Hostname and Port, then set Username, Domain and Password under the Credentials tab.
4. Press **Ctrl+S** to save the connections file before closing the tab.

**Gotcha:** Unsaved edits live only in memory, so a forced restart loses any connection you did not write to disk with Ctrl+S.

### Recipe 2: Store a shared credential once with inheritance

Reuse one set of credentials across an entire folder instead of typing them per host.

1. Right-click a folder and choose **New Connection** to create a template connection.
2. Fill in Username, Domain and Password, then tick the inheritance checkboxes next to those fields so children inherit them.
3. Add child connections under that folder and leave their credential fields blank.
4. Open any child to confirm it authenticates with the folder-level credentials.

**Gotcha:** Clearing an inheritance checkbox on a child detaches it permanently from later parent changes, and reattaching discards any value you typed locally.

### Recipe 3: Open several hosts in one tabbed window

Fan out a set of connections into tabs rather than separate windows.

1. Select multiple connections in the Connections panel with Ctrl+click.
2. Right-click the selection and choose **Connect** to launch them all.
3. Use **Ctrl+Tab** and **Ctrl+Shift+Tab** to cycle between open session tabs.
4. Drag a tab out of the window if you need to see two sessions side by side.

**Gotcha:** Opening dozens of tabs at once consumes memory per session, so cap your concurrent tabs on low-RAM machines.

### Recipe 4: Import an existing PuTTY or .rdp session list

Bring existing host definitions in instead of recreating them by hand.

1. Open **File > Import** and select the PuTTY registry export or a saved .rdp file.
2. Map the imported fields to mRemoteNG columns in the import dialog.
3. Confirm the destination folder so entries land in a checkable subtree.
4. Inspect one imported connection to verify hostname and protocol survived the mapping.

**Gotcha:** PuTTY imports carry sessions only, not stored private keys, so point the new entry at your key file explicitly.

### Recipe 5: Export a password-protected connections file

Hand a credential bundle to a teammate without exposing plaintext.

1. Open **File > Save As** and choose the .xml connections file format.
2. Enter a master password when prompted for encryption.
3. Save to a location and confirm the file opens correctly after a fresh launch.
4. Store the master password separately; it cannot be recovered from the XML.

**Gotcha:** The master password protects the whole file, so losing it means every stored credential becomes unreadable.
​
### Recipe 6: Back up and restore your connection tree

Keep a versioned copy of your connections file before major changes.

1. Locate your active connections file via **Tools > Options** on the Paths page.
2. Copy that .xml file to a dated backup folder outside the install directory.
3. Before an upgrade, also export via **File > Export** as a second safety copy.
4. To restore, use **File > Open** and point at the backup, then save it back to the active path.

**Gotcha:** Opening a backup file and saving directly overwrites the original path, so reopen the intended active file afterward.

## FAQ

### Can I run mRemoteNG sessions over RDP to the machine hosting it?
Yes, but nested RDP sessions block clipboard redirection in some combinations, so test clipboard sharing after connecting.

### Does mRemoteNG support external tools like PuTTY as a connection backend?
It does. You can configure an external application for a connection, and mRemoteNG passes the host and port to that tool at launch.

### Where does mRemoteNG keep its configuration and connections file?
The default location is under your user profile in the mRemoteNG AppData folder, and the exact path is shown under Tools > Options on the Paths page.
​
### Can two people share one connections file on a network share?
Only if they never edit it simultaneously, since mRemoteNG has no conflict merge and the last save wins.

## Notes

mRemoteNG is an independent open-source project; Windows, RDP and PuTTY are products of their respective owners. Feature availability and file paths can change between releases, so check the project changelog for your installed version.

<!-- m:1d36b50ff1 -->
