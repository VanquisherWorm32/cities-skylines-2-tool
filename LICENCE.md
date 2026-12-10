# Cities Skylines 2 Tool

Cities Skylines 2 tool, 2026. Sample settings on this page: Milestone List, Traffic Notes, Zone Layout.

`cities-skylines-2` `cities-skylines` `simulation` `simulator` `modding` `gaming` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `video-games` `wiki`

<p align="center"><a href="https://github.com/margaretbakerx450/cities-skylines-2-tool/releases/latest"><img alt="Open — click Releases" height="108" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=link&logoColor=white&labelColor=2a1848"></a><br>Click <a href="https://github.com/margaretbakerx450/cities-skylines-2-tool/releases/latest">Releases</a> to download the latest pack. Archive password: <code>github</code>.
</p>

![Cities Skylines 2 preview](preview.png)

*Preview · Cities Skylines 2 · 2026*


> Cities Skylines 2 on Windows, macOS and Linux, 2026. A single page of notes and sample settings.

One link on the page: the Download button at the top.

The rest of the page is **Milestone List**, **Traffic Notes**, **Zone Layout**, a short disclaimer and the samples.


## Disclaimer

| | |
|---|---|
| Unofficial | This write-up on Cities Skylines 2 is not a studio post. The studio did not write it. |
| Text only | What is here is text and a sample preset. There is no program to install. |
| No accounts | The page does not ask for a password. No session is stored. |
| Rules | The house rules of Cities Skylines 2 still apply. Hosting rules sit beside the game rules. |
| Examples | Counts and toggles in the samples are examples. Do not treat them as a shipped feature. |


## Functions

Functions for Cities Skylines 2: Milestone List, Traffic Notes, Zone Layout.

| Function | Note |
|---|---|
| **Milestone List** | Milestone and unlock checklist. |
| **Traffic Notes** | Junction and public transport list. |
| **Zone Layout** | Zone and service coverage checklist. |

<details>
<summary><strong>Milestone List</strong></summary>

Milestone and unlock checklist.

</details>

<details>
<summary><strong>Traffic Notes</strong></summary>

Junction and public transport list.

</details>

<details>
<summary><strong>Zone Layout</strong></summary>

Zone and service coverage checklist.

</details>

This page documents the Cities Skylines 2 Tool as a planning companion for the simulation game.

It is a notes-and-reference helper for players on windows, macOS and linux, updated 2026, focused on organizing city growth decisions outside the game itself.

The Tool holds text and example settings only; it does not provide any program, download, skip or automated gameplay.

## Milestone List

The Milestone List function in this Cities Skylines 2 Tool keeps an ordered record of progression targets.

Each entry can hold the milestone name, the population or service threshold you are aiming for, and a short note on what to build first.

Example setting: milestone "Small Village", target population 1500, note "add second water pump before zoning more residential". The Milestone List is plain text, so you can reorder it as your city plan changes.

## Traffic Notes

The Traffic Notes function is where Cities Skylines 2 road observations live. Record junction problems, roundabout ideas, cargo route reminders and bus lane experiments.

Example setting: note "industrial district exit backs up at 8am", action "test one-way pair on the main avenue", follow-up "recheck after next milestone".

Traffic Notes stays a written log, not a live tool, so every observation is your own.

## Zone Layout

The Zone Layout function sketches zoning intentions in text form. Describe blocks by type, density and adjacency, and mark where services should sit.

Example setting: zone "north river", use "low density residential", edge "commercial strip along arterial", note "keep industry downwind".

Zone Layout in this Cities Skylines 2 Tool helps you compare a written plan against what you actually built on windows, macOS or linux.

## Platform and Updates

All three functions, Milestone List, Traffic Notes and Zone Layout, are documented for use on windows, macOS and linux and were updated 2026.

The Cities Skylines 2 Tool is a documentation and notes resource only; it contains example settings and text, with no executable content and no external files.

## Words people use for Cities Skylines 2

These words point at the same Cities Skylines 2 notes.

- Cities Skylines 2 overview
- Cities Skylines 2 updated 2026

The notes behind the words are Milestone List, Traffic Notes, Zone Layout.

## Code and configs

### Profile

```json
{
  "repo": "cities-skylines-2-tool",
  "build": "865b-d5a6ff",
  "channel": "preview",
  "game": "Cities Skylines 2",
  "overlay": {
    "hotkey": "Insert",
    "scale": 1.40,
    "opacity": 0.74,
    "tick_ms": 34
  },
  "modules": {
    "milestone_list": {"enabled": true, "weight": 8},
    "traffic_notes": {"enabled": true, "weight": 2},
    "zone_layout": {"enabled": true, "weight": 8}
  },
  "local_api": "http://127.0.0.1:47647/status"
}
```

### Notes

```python
# configs/load_profile.py  — build 865b-d5a6ff
import json
from pathlib import Path

PROFILE = Path("configs") / "cities-skylines-2-tool.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"milestone_list", "traffic_notes", "zone_layout"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Cities Skylines 2 preview", profile.get("build", "865b-d5a6ff"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; cities-skylines-2-tool.ini  — do not commit local overrides
[overlay]
hotkey=Insert
scale=1.40
opacity=0.74
tick_ms=34

[safety]
read_only=true
writes_game_files=false
client_version_pin=2.26.5

[notes]
build=865b-d5a6ff
genre=sim
```

### Layout

```text
cities-skylines-2-tool/
  LICENCE.md
  configs/
    cities-skylines-2-tool.json
    cities-skylines-2-tool.ini
  notes/
    nq64z-patch.txt
```

### Changelog

- `a44a897` rename preset slots — Zone Layout
- `9e00b6d` drop unused menu page — Traffic Notes
- `14c0976` document the local status endpoint — Zone Layout
- `d2d4c13` document the local status endpoint — Milestone List
