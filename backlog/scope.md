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

## Open questions

- What the grind loop looks like: fixed taps, timer waits, or state read from
  the screen.
- Whether the bot needs screen reading at all for the first slice.
