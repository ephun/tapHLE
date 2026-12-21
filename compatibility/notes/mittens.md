# Mittens compatibility work note

- Branch: `compat/mittens`, from `f76cbb53`.
- Artifact: not yet matched to a canonical Archive.org item. A user's own copy
  was used: `Mittens_1.1_ios_4.3.ipa`, SHA-256
  `6ccb46b8278800ec08b73518db33e0574a273430653a0c5c396f878ca4a9a897`, bundle
  `com.disney.DM.Mittens`, version `1.1` (`1.1.6400`), minimum iOS `4.3`, armv7,
  OpenGL ES 1.1.
- No compatibility report has been submitted. The observations below come from
  development builds, not from a clean committed one.
- Hosts: Linux x86-64 with software rendering, and Ubuntu under WSL on Windows
  11, where a user plays it with sound.

## Click map

320x480 client, portrait. No launch options are needed.

1. Main menu after about 20 s -> Play `(160, 195)`.
2. World Milktown -> `(160, 220)`.
3. Level grid -> level 1 `(74, 92)`.
4. Dismiss the hint with a tap at `(160, 240)`, then drag from `(73, 135)` to
   `(135, 178)` to cut the awning support. The level is won with three gems.
5. Win screen: next level `(160, 357)`, replay `(218, 357)`.
6. In a level, pause is `(305, 22)`; in the pause menu restart is `(278, 40)`.

## Proven facts

- Levels 1 to 3 were completed, and progress survives a restart of the app.
- Every level of all four worlds loads. Random drags and taps in nearly all of
  them caused no crash. Most levels were not played to the end.
- A layer that fades out to zero opacity still has to be animated: its
  completion block starts the next level. The direct presentation path for
  full-screen OpenGL ES layers must therefore not be taken while an overlay has
  animations.
- The game subclasses `NSMutableArray` with storage of its own and calls methods
  only that subclass has, so the subclass has to be instantiated as itself.
- Its Core Graphics font loading path is only reached when `UIFont` returns nil.
  tapHLE never does, so `UIFont` looks for a font file of that name in the
  bundle instead.
- The 133 sound effects are AAC-ELD (`aace`) in CAF files. Converting them to
  16-bit PCM CAF beforehand makes them play. Music is ordinary AAC.

## Known gaps

- AAC-ELD decoding.
- Video playback: intro videos end at once, while their separate music track
  keeps playing into the first level.
- `GKAchievementViewController` and similar screens of online services are nil.
- A user once found some sound effects missing when replaying a level. It went
  away without a change and was not reproduced in recordings of level 3 replayed
  after winning, after losing and from the pause menu. The cause is unknown.

## Next step

Add AAC-ELD support to the audio decoder.
