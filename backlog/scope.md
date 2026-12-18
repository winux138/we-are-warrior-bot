# Scope

Bot for the offline Android game We Are Warrior (Unity IL2CPP).

Goal: automate the grind on the main phone while the player keeps the existing
install and profile.

## Constraints

- Phone is not rooted.
- Single game instance. No emulator and no second profile to sync.
- The bot runs on a PC and drives the phone over ADB (USB or WiFi).
- No AI inside the bot. Decisions come from deterministic code, such as
  timers, fixed taps, template matching, and pixel checks.
- The screen stays on while the bot runs. Set brightness to the lowest step and
  use `svc power stayon usb` to limit battery draw.

## Grind loop

Goal: progress through eras.

1. Pick the current battle.
2. Spam the highest available troop button until the battle ends.
3. On victory, move to the next battle or era and repeat.
4. On defeat, buy upgrades (new troops, spawn rate) and retry the same battle.

## Screen checks

Screens look similar but their text differs, so the bot checks the screen
before it acts. Troop buttons shift slightly when a troop unlocks, so battle
troop taps use template anchors rather than fixed coordinates.
