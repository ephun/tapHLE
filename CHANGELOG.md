# Changelog

## Unreleased for 0.2.4

- Mittens 1.1 is playable. It needed message forwarding, block operations and
  operations that finish on a thread of their own, archives whose objects refer
  back to each other, tap gesture recognizers, and app classes that implement
  their own kind of array. Its intro videos are skipped, and its sound effects
  are silent because they use AAC-ELD, which tapHLE cannot decode yet.

- Apps that bring their own font files get those instead of a substitute.

- Isolate guest framebuffer and renderbuffer names from native window objects,
  fixing black output caused by host-dependent graphics object allocation.

- Preserve inherited UIKit view state while destroying controls, so surviving
  child views are detached instead of retaining a freed parent pointer.

- Use Apple-compatible BGRA texture uploads in the iOS graphics backend.
  Native GLES also rejects unsupported point-size arrays consistently with the
  desktop backend, avoiding a null-pointer crash when apps use particle effects.

- Restore normal layer invalidation so OpenGL-backed views are not replaced
  with empty bitmaps. iOS presentation uses the native drawable, and frame
  rotation no longer requires repeating non-power-of-two textures.

- Sideloaded iOS builds request JIT through StikDebug before launching an app,
  including executable-region preparation on devices with TXM. Missing JIT
  access and guest-memory allocation failures now report an error instead of
  proceeding into CPU initialization. Physical-device validation is pending.

- tapHLE now has a proper window. Open it, see your apps laid out with their
  icons, click one, and press Play. The app opens in its own window and the
  library stays where it is, so closing a game and starting another does not
  mean starting tapHLE again. Add apps with a button, a menu, or by dropping
  them onto the window. Selecting one shows what it is: who made it, which
  version, which device it was written for, how long you have played it, and
  what the compatibility database says about it.

- Settings you set once apply to everything, and any app can disagree. Each
  app has its own settings page, and anything you do not change there follows
  the general setting — so getting one awkward game to behave does not mean
  configuring the rest of them.

- Several versions of one game are one app in the library. A folder holding
  BabyMonkey 1.01, 1.2.3 and 1.3.5 used to fill three places in the grid and
  push everything else down; now it fills one, and the panel beside the
  library is where you pick which version to play — one place, next to the
  rating and the settings that belong to that build, rather than a dropdown
  repeated under every app. The newest is shown to begin with, the
  choice is remembered, and each version keeps its own settings, rating and
  play time — they are different builds, and only you know which one you
  meant.

- The emulator's output has somewhere to go. A Log panel along the bottom of
  the window carries everything tapHLE prints, with search and filters for
  errors, warnings and the part of the emulator a message came from. It is
  hidden until you ask for it, and it keeps recording while hidden. If an app
  stops unexpectedly, tapHLE now says so and offers you the log, instead of
  its window simply disappearing.

- Linux and Android can map tapHLE's sparse 32-bit guest address space without
  charging the full writable mapping against commit limits; pages remain subject
  to ordinary host memory pressure when the guest first writes them.

- Windows portable bundles now include the runtime libraries needed when
  launched from Explorer, and the installer mirrors the bundle layout.

- macOS application bundles now use the current runtime fonts and default options
  layout instead of the retired tapHLE-prefixed paths.

- Android and iOS now use the same Rust and egui library as the desktop app,
  rearranged for phone, tablet, portrait and landscape screens rather than
  reimplemented in Java, SwiftUI or UIKit. Mobile settings, app settings and
  About use full-screen, scrolling pages with finger-sized controls instead of
  desktop pop-up dialogs. Tapping the mobile scroll indicator no longer
  activates content beneath it; dragging the page remains the way to scroll,
  and changing a settings section no longer moves the page to the tapped row.
  Mobile settings omit desktop-only window, path, process and controller
  configuration while retaining device, orientation, touch and import behavior.
  Android can launch an app in that shared window and return to the library.
  The iOS frontend also builds, installs and launches apps in the simulator;
  guest-interface rendering there remains incomplete.

- Linux has a complete portable-bundle layout matching the Windows package:
  executable, guest libraries, fonts, app directory, options, icon and licence.

- Compatibility results from the tapHLE database are shown beside each app as
  five positions: established, unknown, or tested-and-failed. Reporting opens
  the authenticated database form in your browser with the app, version, host
  and build facts already filled in instead of creating or storing a rating
  inside tapHLE; distributed builds never contain a privileged agent credential.

- Every option that could be switched on can now be switched off again:
  `--windowed`, `--portrait`, `--no-landscape-native` and seven more. This
  matters wherever options come from more than one place, because previously
  a setting turned on for a particular game could not be turned back off.

- The emulator's own app picker is gone. It was a second, much smaller library
  screen drawn inside the emulator, and the window described above replaces it.
  Running tapHLE with no app path now says to pass one or to open tapHLE-gui,
  instead of showing the old picker.

- Running tapHLE from a terminal is otherwise unchanged.

- Let games ask which of two moments came first. The question had no answer at
  all, so asking it ended the game.
- Let a game send its own log to a file. Redirecting output that way was not
  supported and ended the game at the attempt.
- Build web and file addresses from text the way games actually write it,
  instead of quitting: any character encoding, and addresses that are already
  complete rather than only bare file paths.
- Show lists whose rows are decorated — with a picture, an accessory, a
  background or an editing control. Setting any of those ended the game, so a
  list that looked slightly fancier than plain text was fatal.
- Let a game say one background job must finish before another. Saying so used
  to end the game.
- Answer a game asking where a shortcut points, instead of quitting. There are
  no shortcuts in the emulated filesystem, and saying so is an answer a game
  knows how to take.

- Answer truthfully when a game asks whether one of its objects supports a
  particular set of features, instead of ending the game over the question. The
  answer is read from what the game itself declared, so it is the same one a
  device would give.
- Stop games quitting when they read settings from a file that is not there.
  Handing on the nothing they got back is ordinary, and it used to be fatal.
- Understand the reply to a web request well enough for games to ask about it —
  its status, its headers, its size. tapHLE has no network, but games name these
  things while handling a failure, and naming one used to end the game.

- Stop games quitting over the parts of their sound setup tapHLE does not
  provide. A game that asks for a mixer, or configures a channel that is not
  there, or leaves a sound format unset because another part of its audio chain
  would have supplied it, used to end on the spot. Those now go quiet rather
  than taking the game with them. Bookworm got its whole start-up sequence back
  this way.

- Stop games quitting when they write an error into their log. Asking an error
  to describe itself is what any logging line does, and it was not answered at
  all, so a game that handled a failure perfectly well died reporting it.
  PapiJump could not get past its start-up network check.
- Let a game ask what one of its interfaces is called. Games use the answer to
  build keys and log lines, and the question had no answer at all, so asking it
  ended the game.

- Text is the right way up. Every piece of writing tapHLE draws for a game —
  button labels, menu items, messages, whole paragraphs — was coming out
  mirrored top to bottom, with the lines of a paragraph stacked in reverse
  order, in any game that draws its interface rather than assembling it from
  pictures. It reads correctly now, wherever the game draws it: on its own
  screens, and on the ones it composes for itself. OLO's menu, Warlords'
  briefing and MazeFinger's in-game labels were all unreadable and are not.

  This also got a game unstuck. Warlords' How To Play screen could not be
  dismissed, because the button that dismisses it was being drawn upside down
  into the dark space below the text, where there was no way to see or press
  it. With the writing the right way up the button is where it looks, and the
  battle behind it starts.

- Shader-based games work and say so. Games needing the newer graphics
  standard drew their frame correctly but it was discarded a moment before
  reaching the screen, so the window stayed black and the game looked broken;
  the picture now appears. tapHLE also stopped announcing at every launch that
  it only supported the older standard, which was untrue and put people off
  trying games that run.

- Let a game ask which screen the player is actually looking at. A game that
  checks this before deciding what to do next used to stop on the spot; the
  answer now accounts for a pop-up screen covering the one underneath, which is
  the case the question is usually asked about.

- Stop games crashing on startup the moment they ask to be told about the
  network. tapHLE remembered *where* the game had put the details of that
  request rather than the details themselves, and by the time it answered, the
  game had reused that memory — so the answer went to the wrong place and the
  game stopped. Flight Control HD could not start at all, and now plays again.

- Tell a game who owns its files and what they may do, instead of nothing. A
  game that asks a file for its owner, its group or its permissions used to get
  no answer at all, and a game that then uses the answer without checking stops
  on the spot — a long way from anything to do with files.

- Let a game edit a piece of text in place — swap out part of it, cut a piece,
  paste something in the middle. This is the one operation every other way of
  changing text is built from, and it was the one that was missing, so a game
  that rewrote a line rather than building a new one stopped there.

- Building up a piece of text no longer gets slower the longer it gets. Adding
  to the end of a string rewrote the whole string every time, so a game
  assembling a level file a word at a time did more and more work per word and
  held on to every intermediate version. One level load spent eleven gigabytes
  this way; it now spends a fraction of that.

- Stop ending a game when it hands the graphics driver a nonsense size. A
  negative buffer size is something OpenGL has an answer for — it refuses the
  call and the game carries on — and tapHLE was treating it as impossible
  instead. Cut the Rope's first level did this and could not be opened.

- The buttons in a game's button bar work. A bar built in Interface Builder came
  up with nothing in it, and because the bar is still there — invisible, and on
  top — it swallowed every tap aimed at the buttons the game had drawn beneath
  it. Games whose entire menu is a button bar could not be started at all;
  Labyrinth's Play button now opens its level list.

- Fix a crash on a game's first launch that came from tapHLE releasing
  something it did not own. Animation timing was the thing being freed early,
  so what a game saw was a crash a few frames after an animation, with nothing
  to connect the two. Dizzy Bee 2 could not get past its own tutorial on a
  fresh install.

- Let a game set a timer that calls something it has already prepared, rather
  than only a plain method. Games use this when the thing the timer should do
  needs arguments a timer cannot supply, and there was no way to make one, so
  the game ended when it tried.

- Show a picture beside a row in a list. A game that puts an icon next to each
  entry — a level, a save, a track — asks the row for its picture well while
  filling the row in, and there was nothing there to ask, so the game ended at
  its own list. Labyrinth 2's level list did exactly that.

- Stop ending a game when it puts one of its screens in a place further along
  than it has screens so far. Games that build a screen out of order do this,
  and the answer is simply to put it on top, which is what the game meant and
  what a device did. FallDown! ended the moment Play was pressed.

- Hand a game its own text back as bytes, a piece at a time. A game that fills
  a buffer it owns — to build a key, write a file, or send a message — had no
  way to ask for that and stopped when it tried.

- Games that work out routes can do so. The collection Core Foundation provides
  for "which of these is the cheapest to try next" — the thing every path search
  is built around — did not exist, so a game that started a level with any kind
  of route-finding ended there. Fieldrunners now loads a level and draws it.

- Read numbers with a decimal point out of text. Games keep level geometry,
  timings and positions in text files, and reading a whole number worked while
  reading a fractional one did not exist at all, so the game ended at the first
  number with a point in it.

- A game that reads through a text file until there is nothing left now gets to
  the end of it. Being asked to read past the end was answered as though
  something had been read, so a game looping until it ran out never ran out:
  one level load sat on the last seven characters of a line twelve million
  times, taking a gigabyte a minute with it, and never started the level.

- Reading a text file no longer gets slower the further into it a game gets.
  Every step of reading through text — take the next word, check for this
  marker, read this number — was copying everything that came after it first,
  so a game working through a level file did more copying than reading and
  could spend gigabytes on a file of a few hundred kilobytes.

- Let a game move a folder. Moving a file worked and moving a folder was not
  implemented at all, so a game that keeps a set of files together and puts the
  whole folder into place — the ordinary way to save without risking a
  half-written save — stopped dead. Everything inside the folder moves with it.
  Fieldrunners could not get past its own start-up, and now reaches its menu.

- Answer when a game asks a folder about itself. A game that keeps saved games
  in a folder asks the folder for its details before it reads a single save,
  and tapHLE had no answer for how big a folder is — it stopped the game
  instead. So a game could be saved once and then never opened again: the first
  session played fine and the second died on the screen that lists what you
  saved. Folders now answer for when they last changed, too, which a game that
  keeps its artwork in folders asks about every time it starts.

- Let a game get past the sliding menu of choices that comes up from the bottom
  of the screen — the one for "share", "restart", "delete" and the like. tapHLE
  cannot draw it, and it did not exist at all, so a game that offered one ended
  there. It is now reported as dismissed by its Cancel button, the same as the
  pop-ups above, so nothing is ever chosen on the player's behalf.

- Stop ending a game when it compares a piece of text against a setting it does
  not have. Looking something up, finding nothing, and comparing anyway is
  harmless — the missing one simply sorts first — and it used to end the game.

- Read a text file without being told what encoding it is in, and say which one
  it turned out to be. This is the modern way to load a text file a game did not
  write itself, and it did not exist, so the game stopped there.

- Support the plain "collection of unique things" games keep in the older,
  lower-level style — creating one, adding to it, counting it, emptying it and
  walking it. None of it existed, so a game that kept, say, the set of notes
  currently on screen ended the moment it made one. Tap Tap Revenge 3 does this
  as a song starts loading.

- Show the contents of a list a game builds once and never refreshes. Lists
  filled in as a screen is prepared came up empty, because tapHLE only ever
  asked a game for its rows when the game explicitly demanded a refresh —
  something a game has no reason to do the first time. Tap Tap Revenge 3's song
  list was blank and now shows its three songs with their artwork.

- Stop ending a game when it prepares a call and leaves some of its arguments
  empty. Leaving them out is ordinary — the missing ones simply count as
  nothing — but tapHLE treated it as a mistake and quit. Tap Tap Revenge 3 did
  this while opening its main menu and never got there.

- Let games slide one screen in over another. The names for which edge such a
  slide comes from were missing, and a missing name reads as nothing at all, so
  a game asking for one stopped dead — nowhere near anything to do with
  animation. Tap Tap Revenge 3 did this the moment its song list opened.

- Let a game set up an object from a whole block of saved settings at once,
  rather than one setting at a time. Games that keep the description of a
  scene in a data file hand the whole description over in one go, and that
  way of doing it did not exist, so the game ended the moment a scene was
  built. The Jim and Frank Mysteries HD builds every element of every scene
  this way.

- Fill in the settings of a scrolling view. A game configures such a view
  before showing it — whether the scroll bars appear, where the content
  starts, how far it is inset — and then asks it what state it is in. Six of
  those settings were missing and any one of them ended the game. The letter
  that opens The Jim and Frank Mysteries HD's first chapter is one of these
  views.

- Stop insisting a rectangle's centre survive being trimmed to the last
  decimal place. Trimming a margin off a rectangle is one of the commonest
  things a game does when laying out a screen, and tapHLE checked its own
  arithmetic afterwards with a comparison that ordinary numbers fail, so the
  game ended. Trimming away more than a rectangle holds is now answered the
  way it should be, too, instead of ending the game.

- Copy a game's data templates properly instead of ending the game. Games read
  a layout or a set of properties once and then take a private copy for each
  thing they build from it. The call that makes such a copy did not exist, so
  the game quit the moment it was used.

- Read the positions and sizes games store as text without insisting on one
  exact spelling. Games keep the layout of a screen — where each picture and
  button goes — in data files, written as text like `{{0,0},{1024,768}}`.
  tapHLE only accepted the variant with spaces after the commas, and silently
  treated the rest as zero, so every element ended up with no size at all.
  The Jim and Frank Mysteries HD writes its menu one way and its chapters the
  other, which is why its menu appeared and every chapter was a black screen.

- Play the compressed sound files a great many games of this era ship. Apple's
  own conversion tool produced them by default, and tapHLE could not read them
  at all — The Jim and Frank Mysteries HD has 267 sounds and not one of them
  worked, so the game was silent, and its opening story sequence sat waiting
  forever for narration that could never play. Games that wait on a sound
  finishing now get on with it.

- Draw the parts of a game's interface it paints itself, the right way up.
  Panels, buttons and dialogs a game draws by hand — rather than assembling
  from images — were never drawn at all: they were fully working, fully
  touchable, and invisible. Where such a panel covered the screen, as the
  Crystal sign-up screen does in The Jim and Frank Mysteries HD, the result was
  a game that ignored every tap, because the only way past the panel was a
  button nobody could see. They now appear, and appear in the correct
  orientation rather than upside down.

- Let a game get past a pop-up that has only one button. tapHLE cannot draw
  pop-ups, so it tells the game one was dismissed; for a pop-up offering a
  single "OK" it used to say nobody pressed anything, which the game reads as
  the message never having been acknowledged, and it waits there. A pop-up
  with one button is an announcement rather than a question, so that button is
  now reported as pressed. Pop-ups offering a real choice are untouched and
  still press nothing, because picking one would be choosing for the player.
  Mr. Oops!! stopped at its mission briefing and now starts a stage.
- Tell a game its network request failed instead of leaving it waiting.
  tapHLE has no network, and it used to say so by refusing to build the
  request at all — which no real device does even in airplane mode, so no
  game has code for it. Games carried the empty request forward and either
  hung on a sign-in, a leaderboard or an advert that could never answer, or
  quit outright. The request is now built normally and the connection reports
  that there is no internet connection, which is the failure games already
  know how to handle. Mr. Oops!! was quitting during startup on its Twitter
  sign-in, which this gets it through.
- Stop games quitting on startup when they watch the clipboard for changes.
  The names a game needs to ask for those notifications were missing, and a
  missing name is not an error a game can see — it reads as empty and the
  game quits on the spot, nowhere near anything to do with copy and paste.
  Together with the network fix above, this is what gets Mr. Oops!! to its
  title screen.
- Draw the shapes and outlines games ask for directly instead of quitting:
  circles and ovals, rectangle outlines, sets of separate lines such as
  grids and tick marks, and the "cut out the overlap" style of filling.
  Games used these for meters, buttons, minimaps and score panels, and any
  one of them ended the game where it was called.
- Get rectangle arithmetic right where games rely on it: asking whether a
  rectangle is empty, tidying up one that came out backwards, combining two
  into the box that holds both, and slicing a strip off one edge — the
  standard way a screen is divided into a bar and a content area. All four
  used to end the game.
- Remember a drawing colour set as a list of numbers rather than as a colour
  object. This is the older of the two ways to choose a colour and games use
  it constantly; tapHLE could not, because it was discarding the colour
  space that says how to read the list. Saving and restoring drawing state
  also used to lose the outline colour, so a game that changed it
  temporarily kept the change.
- Let games inspect and adjust their own classes while running: finding an
  instance variable by name and reading or writing it, listing a class's
  methods, walking the list of loaded classes, and swapping an object's
  class. Libraries games bundle — JSON parsers, key-value observers,
  analytics — do this routinely, and each call ended the game.
- Tell a game when it has modified a collection while looping over it,
  instead of quitting on the check itself. This is the most widely
  referenced piece of system support tapHLE was missing: every game
  containing a `for...in` loop refers to it.
- Decode the escaped characters in a web address. Games needed this to read
  any value back out of a URL — a score, a name, a setting — and it was the
  single most commonly used method tapHLE did not have. Padding and
  truncating a string to a fixed width, and replacing part of one, are in
  too.
- Stop games quitting when a screen is told the system is running low on
  memory, or when it releases its view. Games override both to free artwork
  and then call through to the system, and it was that call through that had
  nowhere to go.
- Support the 3-D transform type games use for flip and card-turn effects,
  so building one no longer ends the game. Note that a transform handed to a
  layer still does not change what is drawn; this is the arithmetic, not the
  display.
- Report the device's network addresses, and let a game release the list
  afterwards. The release step is in Apple's own sample code for finding
  your own address, so it ran in a great many games and ended every one of
  them.
- Add more standard C that games expect: bounded string searching and
  joining, parsing large numbers, and the older byte-copy spelling.
- Draw gradients. Games of this era used them for almost every background,
  button and title bar that was not an image, and asking for one used to end the
  game on the spot — so a game that drew a gradient anywhere during start-up
  could not run at all. Both the straight-line and the circular kind now draw,
  and the options that say whether the colour continues past each end are
  honoured. The one visible limit: tapHLE still cannot clip, so a gradient meant
  for a small rounded shape spreads sideways across the whole view.
- Say which of a game's own internal checks failed. When a game's built-in
  assertion fires it names the file, line and condition that gave up; tapHLE
  used to throw all of that away and stop with a message about itself instead,
  so a game that had diagnosed its own problem looked like an emulator bug.
  Games that shut themselves down by signalling now report which signal too.
- Stop games quitting on a handful of common system calls they were entitled to
  make: asking an object or method for its name, asking what thread priorities
  are available, setting up a thread's stack, and the bounds-checked string
  formatting that newer compilers emit automatically. Each of these ended the
  game outright, usually during start-up. Chosen by measuring which missing
  pieces stopped the most games rather than whichever turned up next.
- Show lists that set their own section spacing, instead of quitting.
- Let games inspect their own loaded code, which some do at startup to find
  their resources. Previously that ended the game.
- Start landscape games the right way round. A game that only says which way up
  it goes in its code, rather than in its bundle information, used to open
  sideways in a portrait window with its edges cut off, and needed
  `--landscape-left` passed by hand. tapHLE now asks the game at startup.
- Let games create and save their own files. tapHLE told a game that any folder
  it had not made yet already existed, so games skipped creating their save
  directories and then failed, much later, when they tried to write into them.
  Games that ask what went wrong, or that sort saved games by date, no longer
  stop the emulator either. Crafted now generates and saves a world.
- Stop `--headless` crashing during startup on games that ask the system what
  languages the player prefers, which is most of them. The crash reported only
  an internal error, and it happened before the game did anything worth
  watching. Games that need a real window for their graphics still cannot run
  headless, but they now say that instead.
- Show a landscape game's launch image the way it was drawn. tapHLE looked only
  for `Default.png` — the portrait image such a game never actually shows — and
  then turned it on its side to fill the window, so games opened on a squashed,
  sideways splash. Games that ship a left- and a right-handed image, such as
  Baby Monkey, were also handed the one for the opposite orientation and came up
  upside down.
- Stop Unity games aborting when their garbage collector restores access to
  memory it had released. tapHLE has no page protection to apply, so refusing
  the request described tapHLE rather than the game's memory, and Mono shut the
  app down over it.
- Stop claiming OpenGL ES support for vertex array objects, which tapHLE does
  not have. Games that believed the claim drew whole scenes with another
  object's geometry; Cubed Rally Redline's track and terrain were invisible.
- Say which file a failed `open()` was looking for. The warning previously
  printed only the address the filename happened to sit at, so a game quietly
  missing a level or a save gave no clue what it wanted.
- Let older JSON parsers reserve mutable byte storage and access NSObject's
  root ivar offset, advancing Cubed Rally Redline's review and results paths.
- Let OpenGL ES 1 games use non-power-of-two textures and render targets on
  Windows, fixing games that otherwise disable their requested display mode.
- Keep running when a game builds a Foundation collection by hand instead of
  through `+alloc`. JSONKit, which many games bundle to read JSON, does this,
  and it previously ended the app the moment a parsed result came back.
- Stop Unity games dying when their garbage collector recycles memory. Mono's
  collector releases and reclaims its own heap by re-mapping it in place, and
  tapHLE refused, so the game shut itself down — in Cubed Rally Redline, while
  loading a second race.
- Rebrand the fork as tapHLE across the executable, crates, runtime resources,
  internal symbols, tests, and packaging.
- Define Windows game compatibility as the product focus, with macOS retained
  for development and Android outside the active support scope. Running on
  modern iOS remains a likely future direction, but no iOS host ships yet.
- Add AI-agent contribution guidance, provenance rules, upstream quarantine
  instructions, game-focused issue forms, and repository policy checks.
- Add a simple self-service guide for people using coding agents to improve a
  game they care about.
- Move the current compatibility record to the live tapHLEdb service while
  retaining legacy JSON records for migration and offline validation.
- Add exact Archive.org compatibility provenance and verified three-star
  in-game milestones for Ricky, Baby Monkey, Cops & Robbers, and SPYmouse HD.
- Add MP3 streaming support, AudioQueue OpenAL source cleanup, clean
  secondary-thread shutdown, and state-aware EAGL frame capture for
  agent-driven Windows testing.
- Start hundreds of apps that previously died before showing anything. Support
  was chosen by surveying where 1501 apps stop and fixing the most common
  causes: Objective-C autorelease-pool and exception-handler entry points,
  runtime class creation, integer-division and C++ allocation builtins, and a
  large set of Foundation, UIKit, Core Animation, Media Player and Audio
  Session constants that apps read during startup.
- Stop treating ordinary runtime conditions as fatal. Retaining a constant
  string, asking for a class that does not exist, an out-of-range array index,
  a mapping the allocator cannot satisfy, and messaging an object that was
  released too many times are all defined or recoverable on a device, and each
  previously ended the app.
- Add UITabBarController, UIToolbar, UIProgressView, UIPageControl,
  NSURLProtocol, NSCondition and NSUbiquitousKeyValueStore, and let nibs decode
  bar items, colours in more colour spaces, and navigation and scroll view
  properties.
- Verified three-star in-game milestones for Tap Tap Revenge 2, Omium,
  Parachute Panic HD and Scoops, and a two-star start for JellyCar.
- Start more apps still: glGetIntegerv now answers for every parameter rather
  than only integer ones, and Objective-C block retention, run-time class
  creation, Core Graphics colour components, Foundation allocation zones and
  extended-attribute calls all work.
- Stop ending the app over ordinary input. A locale identifier carrying a
  script or a numeric region, an OpenGL ES parameter name the backend does not
  know, a nib that produces no objects or sets no view, a message whose
  declared argument types disagree with the receiver's, and an application
  started without a delegate class are all things a device accepts, and each
  one previously aborted at launch.
- Keep going through more ordinary input still. Scheduling a timer that is
  already scheduled, asking for virtual-memory statistics with room to spare,
  reading a localized string from a bundle other than the main one, messaging
  an object whose class is no longer there, loading data that is not valid text
  in the encoding it was declared to be in, loading an image in a format tapHLE
  cannot decode, `dlopen` of a library that is not present, asking a Core
  Foundation array for a starting capacity, enabling or hinting an OpenGL ES
  capability the backend does not model, setting an audio unit property on the
  input bus, transforming by a matrix that has picked up a NaN, and running
  `sscanf` off the end of its input are all things a device takes in its
  stride, and each one previously ended the app where it happened. The same
  reading of the survey also cleared an `Info.plist` that writes its supported
  orientations as a string or a dictionary rather than an array, a table view
  whose delegate sets no row height, and a `CFPreferences` call that names the
  app's own bundle identifier rather than the current-application constant. Of
  the 72 apps a survey of 1501 found stopping at these points, all 72 now get
  past them.
- Read what apps were already asking for. NSScanner scans hexadecimal numbers,
  `NSURL` accepts a `file:` URL wherever a URL string is accepted and reports
  the path of a URL that has a scheme and host in front of it, `.strings` files
  load whether they are UTF-8 or UTF-16 and whether or not their keys are
  quoted, a byte order mark is consumed rather than left at the front of the
  text, and `sscanf` reports the end of its input as `EOF` rather than as no
  match.
- Run games built with Unity. The engine now starts, loads its Mono runtime and
  scenes, and reaches gameplay. This needed the 64-bit integer-to-float
  conversion helpers a managed runtime uses for ordinary arithmetic, the UTF-16
  and mutable entry points of `CFString` and `CFData`, detaching a renderbuffer
  from its drawable when a surface is rebuilt, and a Core Motion that describes
  a device without a gyroscope instead of stopping when asked for one.
- Stop freezing when an app asks for memory at a particular address. Where the
  requested address could not be used, only one of the two reasons it might be
  unusable was recovered from, so a mapping could be refused with most of the
  address space free. An allocator that retries — which is what a managed
  runtime does — then never got its memory, and the game sat on its last frame
  looking as though it were still running.
- Cubed Rally Redline reaches its menus, car select and a race, and now draws
  them. It renders landscape directly rather than letting tapHLE rotate the
  screen for it, so it was being rotated twice and the finished frame arrived
  as flat horizontal bands; it now launches in landscape-native mode. Racing,
  crashing, reading the results and starting another race all work.
- Look up a value through a chain of properties rather than only one step. A
  game asking for something two or three objects away — the name of the player
  of the current game — was asking a question tapHLE had no answer for at all,
  and the attempt ended it.
- Tell a game how the pixels of a picture are arranged. A game that asks
  before reading a picture's pixels itself — which is what a game does to
  build its own textures — was asking something tapHLE could not answer at
  all, and the attempt ended it during start-up. Fieldrunners for iPad stopped
  there.
- Stop games quitting while setting up a web view. Saying which kinds of text
  in a page should become tappable — phone numbers, addresses, links — is
  something a game does right after making the view, and it was not understood
  at all, so the game ended before the screen holding the view was ever built.
  tapHLE still draws the view blank, as it always has.
- Let a game ask a collection for the copy of a value it already holds, rather
  than only whether it holds one. Games use this to keep a single shared copy
  of a name or a setting, and the question could not be asked at all, so
  asking it ended the game. PapiJump stopped there during start-up.
- Measure a line of text the way a game asks for it when the line has a
  width to fit into. tapHLE could measure text on its own and text inside a
  box, but not this third way, which is what a game uses to lay out a label
  before drawing it — so asking ended the game. Ragdoll Blaster 2 and its
  free version both stopped there.
- Stop games ending when they look something up under a key that turned out
  to be nothing. Finding nothing is an ordinary answer, and games are
  written to take it, but tapHLE stopped on the spot instead. Every version
  of Fieldrunners died this way while building its first screen.
- Divide and take a remainder in one step, the way some games' arithmetic is
  built. tapHLE understood one of the two spellings compilers use for this
  and not the other, and a game built with the other could not do that
  arithmetic at all, so it never started. OLO 1.31 stopped there.
- Stop games quitting while arranging a layer's contents. Saying how a
  picture should sit inside the space it is given is something a game does
  while building its screen, and the instruction was not understood at all,
  so the game ended there. Zippo Lighter 1.1 stopped during start-up.
  tapHLE still stretches contents to fit, as it always has.
- Stop games quitting when they ask an object for a setting it does not
  have. Asking for something that may not be there is how optional
  configuration is read, and a game handles being told there is nothing —
  but tapHLE ended the game over the question. All four versions of
  Spaceteam stopped during start-up. Setting an absent value was already
  survivable; now reading one is too.
- Sort text the way a game asks for it, ignoring case. The comparison did
  not exist at all, so a game sorting a list of names ended there — every
  version of Doodle Jump stopped during start-up. Sorting text with
  accented or non-English characters also no longer ends the game: the
  order is not yet the one a device would give, but that is a better
  answer than stopping.
- Let a game respond when the player changes page with the row of dots at
  the bottom of a screen. tapHLE treated that row as decoration rather than
  as a control, so a game asking to be told about it ended there. Both
  Carnivores games stopped during start-up.
- Give games the evenly-spread random numbers they ask for. The call had no
  implementation at all, so a game using it ended at the first one it
  needed — all four versions of Spaceteam stopped during start-up.
- tapHLE can play back a recorded route through a game by itself, with
  `--replay`. It presses the buttons internally rather than moving your
  mouse, so it works the same on every system tapHLE runs on, it does not
  need its window in front, and it cannot wander off and click something
  else on your desktop while it runs.
- Stop games quitting when they turn their text into bytes. tapHLE knew a few
  ways of writing text out and ended the game on any other, and on any letter
  outside plain English even in the ways it did know — so a name with an accent
  in it was fatal. Three versions of Super Hexagon and Don't Look Back all
  stopped during start-up on this, and now get as far as asking for the network
  instead. A conversion tapHLE cannot make is simply reported as not made, which
  is the answer games are written to expect, and the ones it can make it now
  makes exactly, including the two-byte way of writing text used worldwide.
- Answer a game that asks how this device reaches the internet. Games ask on
  start-up, usually through an advertising or analytics kit, and the question
  had no answer at all: three versions of Super Hexagon, Don't Look Back and
  two of Fieldrunners all stopped there before showing anything. The answer is
  the true one for a machine with no proxy set — nothing in the way, connect
  directly — and it is a real answer rather than a blank, which matters because
  a game handed a blank reads it as an address and stops on the spot.
- Save a game whose saved numbers are large or unsigned. Two kinds of number
  could be held but not written, and a game that put one in its save file was
  ended by the attempt to save — all four versions of Doodle Jump stopped this
  way during start-up, before drawing anything.
- Let a game read the end of a file. Asking for more bytes than are left, or
  reading an empty file at all, ended the game instead of giving it what was
  there — which for a game reading its own settings on start-up is fatal the
  first time it runs, before any settings exist. Mr.Oops!! stopped five seconds
  in, reading four bytes of an empty save, and now runs on.
- Tell a game what kind of thing it is holding. A game handed a value by the
  system — out of a settings list, a saved file, or an answer from the phone —
  asks whether it is text, a number, a yes-or-no, a list or a table before
  using it, and the question could not be asked at all. Three versions of
  Super Hexagon and Don't Look Back stopped there during start-up. Comparing
  two such values now works for every kind as well, where before anything but
  text ended the game.
- Let a game ask its own graphics program what settings it has. Modern-style
  games look through the list when they start, to connect each setting to the
  value they will feed it, and the question did not exist, so the game ended
  at the first one. Organ Trail Director's Cut now starts and keeps running;
  Ski Safari and Temple Run 2 get past it and stop later on other things.
- Set up a scrolling view the way games actually set one up. Six of the
  switches a game flips while building one did not exist, and flipping any of
  them ended the game — one at a time, so fixing one only revealed the next.
  Doodle Jump and Doodle Jump HD died during start-up on three of them in a
  row and now reach their main menu, drawn correctly.
- Let a game save into a container it prepared itself. There are two ways to
  write a saved game and only one existed, so a game that makes its own space
  for the save and hands it over — which is what a game does when it wants to
  add something of its own alongside — ended at the attempt. Doodle Jump
  v3.1.1 and v3.4 both save this way.
- Save a file whose contents a game is still building. Three kinds of value
  were only recognised in their finished form, so a game that saved one it
  could still change — the ordinary case when the game assembled the save
  itself — ended at the attempt rather than saving.
- Let a game say it has finished reading a saved file. Saying so was not
  possible, so a game that loaded its save successfully was ended by the line
  that closes the file. Doodle Jump v3.1.1 and v3.4 both stopped there.
- Survive a game asking for tilt readings at an impossible rate. Two games ask
  for them infinitely far apart during start-up — the result of dividing by a
  frame rate that is zero — and tapHLE tried to honour it and ended the game on
  the first reading. Doodle Jump v3.1.1 and Doodle Jump HD both now start and
  draw their menus.
- Support the kind of animation that moves something through a series of
  positions rather than straight from one to another. The whole kind did not
  exist, so a game that used one ended the moment it made it. Doodle Jump
  v2.7.1 and v3.4 both do, during start-up.
- Let a game hand a whole 3D transformation to an animation. There was no way
  to wrap one up as the animation wants it, so a game that rotates or scales
  something this way ended at the attempt. Doodle Jump v2.7.1 and v3.4 both do
  during start-up.
- Run several animations together as one. A game that groups them — to move
  and fade something at the same time — ended the moment it made the group,
  and the group is now the animations it holds. Doodle Jump v2.7.1 and v3.4
  both do this during start-up, and all four versions of Doodle Jump now start
  and draw their menus.
- Stop ending a game when it animates something tapHLE cannot animate. There
  are properties the animation still does not know how to move, and reaching
  one used to end the game; the property now simply changes without the
  travel.
- Let a game put away a web page it was showing. A game that opens one — for
  news or an offer — and then closes it as play begins was ended by the
  closing. Doodle Jump does this at the moment a round starts, so the game
  could not be reached at all; a round now plays.
- Answer a game asking which way of storing its text is cheapest. The question
  had no answer at all and ended the game; Ski Safari asked it during start-up
  and now reaches its title screen.
- Answer a game asking what machine it is running on — how many processors and
  how much memory. Games ask on start-up to decide how much work to do at
  once, and the question ended the game instead of answering. Crossy Road and
  Smashy Road Wanted both stopped there.
- Let a game find the paragraph a piece of text belongs to. tapHLE could find
  the line but not the paragraph, and asking for the paragraph ended the game.
  Both Carnivores games ask while laying out their briefing text.
- Scroll something into view when a game asks for it. The request did not
  exist, so a game that scrolls to show the item it just selected ended
  there — and the scroll now actually happens, by the shortest distance that
  brings the item on screen. Both Carnivores games do this while building
  their menus.
- Support the documented way of building your own kind of list, text or
  lookup table. A game that supplies its own storage for one — the way Apple's
  own documentation says to — was quietly given tapHLE's storage instead, so
  it answered questions about a container that was always empty while its own
  count said otherwise. Creating one at all ended the game.
- Two more names games look for are now there: the one that holds an app's own
  title, and the one that means "nothing" inside a list. A name a game looks
  for and does not find is not a warning it can see — it is a crash a moment
  later, somewhere else.
- 64-bit apps are turned away by name, and kept out of the library. tapHLE
  emulates a 32-bit machine, so a 64-bit app was never going to run; it used
  to be reported as a file that could not be read, which reads like a damaged
  download. It is now refused with the actual reason, whether it is dropped on
  the window, added from the menu, or found while scanning a folder — and it
  does not take a place in the grid as an app that will never start.
- Games look much closer to how they looked on a phone. tapHLE had three
  substitute fonts and used one of them for everything; it now has twenty-two,
  chosen one by one for the iPhone fonts they stand in for — a geometric sans
  for Futura, a Clarendon for Superclarendon, a script for Snell Roundhand, a
  chalk-like face for Chalkduster, and so on. Where a font was picked to match
  the original's *spacing* rather than its shapes, it still is, so text that
  used to fit its button still does.
- If you already have the font a game is asking for, tapHLE now uses it. It
  looks through the fonts installed on your computer for the real thing before
  falling back to a substitute, so someone with Helvetica gets Helvetica.
- You can choose the fonts yourself. Settings has a Fonts page listing every
  iPhone font tapHLE knows about and the font it draws for each, and you can
  change any of them to a font tapHLE ships or one installed on your computer.
  Set it once for everything, or for one game only.
- Fixed an ugly patch of the window where the app list's scroll bar and the
  edge you drag to resize the details panel sat on the same two pixels, so
  moving the pointer across it flipped between the two and neither the
  pointer nor the drawing said which one a drag would get.
- You can now put a game's controls where they belong by looking at the game.
  Its own **Settings… ▸ Controls** has a **Place controls on the screen…**
  button, which opens the game's screen as a canvas: press **Show the app's
  screen** and the game starts in its own window, play it to the screen you
  want to map, then press **Take the picture**. You drag a marker onto the
  button you want and pick what presses it. Nothing is applied until you press
  Save, so Undo and Cancel really do undo. Setting this up used to mean working
  out a coordinate by eye and typing `--button-to-touch=A,470,310`.
- You decide when that picture is taken. The game stays up until you ask for
  it, with no timer of any kind, because only you can tell a publisher's logo
  from the screen your controls belong on.
- Controls can be bound to the keyboard, so tapHLE is playable without a
  controller. Any control can be a key — select it, press **Press a key**, and
  press the one you want — and a stick zone can be steered with the arrow keys
  or with W, A, S and D, diagonals included. On the command line these are
  `--key-to-touch=` and `--key-dpad-to-touch=`.
- The folders tapHLE ships alongside itself have lost their `tapHLE_` prefix:
  dylibs, fonts, apps, sandbox, options.txt, settings.json. They
  carried one because an install folder is not necessarily one tapHLE owns, and
  a bare `apps` or `fonts` can collide with whatever else is in there. They now
  live in a folder of tapHLE's own, so there is nothing to collide with.
- tapHLE is one program now. `tapHLE.exe` opens the app library when you start
  it with nothing, and runs an app when you give it one — the same command line
  it always took. There is no separate `tapHLE-gui.exe` to know about, and
  nothing to keep in step: one thing to pin to a taskbar, one thing in the
  installer, one thing to copy somewhere else.
- Developer mode can now run a game inside the tapHLE window's own process
  rather than starting a second one. It is how tapHLE will have to work on a
  phone, where an app is a single process, and it is off by default on a
  desktop because a second process is better there in every way that matters:
  the library window keeps working while you play, the game's log reaches the
  log panel, a crash cannot take the library with it, and you can run more than
  one game at once.
- Starting the tapHLE window from a terminal now shows you its log there as
  well as in the log panel. A windowed program on Windows has no console at
  all, so anything it had to say before it got as far as the panel — a settings
  file it could not read, the compatibility database refusing a connection —
  went nowhere. Double-clicking the program is unchanged: no console appears.
- A stick zone is now drawn as a circle, and a new one is a circle rather than
  whatever shape the app's screen happens to be. It stands for a thumb sweeping
  a stick, which reaches every direction equally; the old zone was a quarter of
  each axis, which on a portrait phone came out as an 80 by 120 oval. It is
  also centred on where you click instead of hanging below and to the right
  of it.
- A control's caption stays with its control. A long one — **Left shoulder**,
  **Arrow keys**, or a name you type yourself — used to be drawn as a single
  line straight through the marker and off the edge of the canvas. It now wraps
  under the marker, on a backing dark enough to read against the game's own
  screen, and never leaves the picture.
- Because a control is now stored as a position on the screen rather than a
  pixel, the same layout means the same place whichever device a game is
  emulated as, and however the screen is turned.
- Settings ▸ Input is now Settings ▸ Controls, and says what each setting does
  to the thing in your hands rather than naming the emulator option behind it.
  The right stick's pointer can be steadied from here at last — smoothing and
  a hold-still radius, which stop a tap being read as a drag in menus that are
  fussy about it. Those two existed only on the command line before.
- A game's own settings can now switch cursor steadying back off. It could
  only ever be turned on, so the seven games that ask for it in
  `tapHLE_default_options.txt` were stuck with it.
- A general setting no longer overrides a fix tapHLE ships for one game. 57
  games need a particular orientation to draw correctly, and setting one
  orientation for everything used to quietly break all of them. The order is
  now least specific to most: your general settings, then what tapHLE ships
  for that game, then your settings for that game — so you can still
  countermand anything, for the game it concerns.
- Settings you change in the window now apply when you run a game from a
  terminal too, and the other way round. Everything you set — the general
  settings and each app's own — is kept in one file, `tapHLE_settings.json`,
  which the emulator reads for itself. Before this the window kept its
  settings privately and passed them to the emulator as command-line
  arguments, so anything you had not explicitly set fell through to
  `tapHLE_options.txt`, a file the window never showed you, and the same game
  could behave differently depending on how you started it. Your existing
  settings move across the first time you open the window.
- Every on-or-off setting now says which state it is in. Each row used to end
  in a second checkbox that restated the setting's name in different words —
  **Tilt with the left stick** followed by a ticked, greyed-out box called
  **The left stick tilts the device** — leaving two boxes on one line with no
  way to tell which decided what. There is one **On**/**Off** pair instead,
  which still reads correctly when the row is following a setting from
  somewhere else.
- The virtual cursor's two sliders no longer sit crammed into a row built for
  one control, with the second slider's label stranded far to the right of the
  setting it belongs to.
- `--deadzone` now rejects a value outside 0 to 1 with a message that says so.
  It was being checked as though it were an angle, so anything from -360 to 360
  was accepted: a negative one crashed tapHLE the moment a stick moved, and one
  above 1 quietly swallowed the stick's whole range and looked like a dead
  controller.

### Known limitations

- Throwing an Objective-C or C++ exception is still unimplemented and reports
  itself clearly; registering the handlers, which is what almost every app
  actually needed, works.
- UITabBarController and UIToolbar hold and report their contents but are not
  drawn, so an app relying on the tab bar to change tabs stays on the first tab.
- Zoom, pattern colours and content gravity are stored and reported back rather
  than applied.
- An animation through a series of positions travels straight from the first to
  the last instead of visiting the ones in between, so it ends where the game
  intended but does not follow the shape the game drew.
- Audio queues cannot render offline, which is how Unity decodes compressed
  clips, so those sounds are missing. The call now fails the way a device fails
  it when the codec is busy, which apps are written to survive, rather than
  ending the game.
- Core Motion reports no accelerometer data. Apps reading tilt through
  `UIAccelerometer` are unaffected; those reading it through Core Motion see no
  movement, so tilt steering does not work in them.

Earlier release history belongs to the upstream touchHLE project and can be
found in its repository history.
