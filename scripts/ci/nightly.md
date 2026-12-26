The newest state of Skald, built automatically. It is for everybody who wants to try what is new and tell us what breaks, not for a game you are about to publish. Make a copy of a project before you open it with this version. The last finished version is [here](https://github.com/{repo}/releases/latest).

Commit [`{short}`](https://github.com/{repo}/commit/{commit}) from {date}{since}.

**Playing together:** {protocol} Skald 0.2.2 and older cannot join.

{new}**Games made with an older version:** `skald upgrade --packages` in the folder of the game brings it up to date and adds the packages it needs, `skald upgrade --undo` takes that back. The editor has a button for it. [From 0.2 to 0.3](https://github.com/{repo}/blob/{commit}/docs/en/upgrade-to-0-3.md) goes through it step by step. A new 2D platform game needs the internet the first time, because it loads a package.

**In a browser:** {player}

**What is not proven**

- Of cards without mesh shaders and ray queries one real one has been tried so far, an Intel UHD Graphics: the editor and Play ran there with the build 575a87f9f. Which kind of game it was and how fast it ran is not known. Menus are drawn in a plainer way on such cards. If the card stops all the same, open the editor and press Play again, it then takes the next simpler way.
- On such cards water has no swell, and it reflects only what is in the picture.
- On a phone 2D games were only tried in the view for phones of a browser on a computer.
- The automatic build has no graphics card. It makes, checks and plays a game without a picture.
- On Linux nobody has run Skald with a graphics card.
- {tests}

| File | |
|---|---|
| `skald-nightly-windows-x86_64.zip` | The engine with editor for Windows. Unpack it and start `skald.exe`, or let the Skald Hub install it |
| `skald-nightly-linux-x86_64.tar.gz` | The same for Linux |
| `skald-server-…` | Only the server, without window and sound. The engine already contains all three |
| `SHA256SUMS` | Checksums of the other files |
