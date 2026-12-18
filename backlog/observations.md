# Observations from one played loop

Screen is 1080x2400 on the Pixel 8. Game is We Are Warrior.

## Main tabs

Five tabs sit along the bottom of the main screens at y around 2200 to 2350.
Tab centers are about x=100, 300, 530 (center, big, selected on the battle
tab), 730, and 930. Each tab switches to a different panel:

- x=100: list of rows with progress bars and cost buttons (looks like troop
  upgrades).
- x=300: 3-column card grid.
- x=530: battle tab. Shows a preview panel with a blue button at about
  (540, 1650) that starts a battle.
- x=730: 4-column card grid.
- x=930: list with section rows.

## Battle screen

- Tap the blue button at (540, 1650) on the battle tab to enter a battle.
- The bottom center has three troop cards around x=465, 675, 855 at
  y around 2030. Tapping a card spawns that troop and starts a cooldown on
  the card. Taps at y=2030 worked; taps at y=2150 hit below the card.
- The bottom left has a panel around x=0 to 270.
- The battle runs while units are alive. With no taps the screen stays
  static, so the battle clock only advances once units exist.

## Battle end

- After winning, a full-screen static screen appears (after_battle_1.png).
  A tap on the middle of the screen (540, 1500) opens a reward panel with
  yellow text on blue (after_battle_2.png).
- A tap at (540, 1680) on the reward panel closes it and returns to the
  home battle tab. The top-left counter changed, so the reward was added.
- Entering a battle and not tapping ends the battle after about 20 seconds
  and returns to the home tab with no reward panel. This is the defeat path
  seen so far.

## Screen tools

- Home screens have a small animated region at x=390..995, y=267..2194.
  Battle screens animate across most of the field.
- Screenshots through ADB PNG take about 0.5 to 0.65 seconds. Taps take about
  0.14 seconds.
