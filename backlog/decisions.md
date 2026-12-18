# Decisions

## 2026-12-18: Transport is ADB from a PC

The bot runs on a PC and uses `adb exec-out screencap` for screen captures and
`adb shell input tap` / `input swipe` for input. This needs no root and no app
on the phone, so the installed game and its profile stay untouched.

## 2026-12-18: No AI in the bot

The bot logic is deterministic code. No model, no LLM, and no learned vision.

## 2026-12-18: Spawn only the rightmost troop card

The rightmost troop card at about (855, 2030) is always the highest available
troop. Never tap the left or middle cards to fill the field with cheap units.

## 2026-12-18: Rejected in-process injection

Modding the APK to inject a bot was rejected for now. On a non-rooted phone a
rebuilt APK has a different signature and installing it deletes the profile.
