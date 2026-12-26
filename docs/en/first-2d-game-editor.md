# Your first 2D game in the editor

A small level seen from the side: ground with a gap, steps, planks to jump onto, five coins and a flag at the end. You make it with the mouse and in the editor, without writing a script, and at the end it is a web page that you can send to somebody. You need to know nothing about game engines.

> The source of the engine and its nightly builds can do this, no released version yet.

For a 3D game there is [the same guide](first-game-editor.md) with walls, a door and two short scripts.

## 1. Make a project

[Get Skald](getting-started.md#get-skald) and double click `skald.exe`. If Windows warns, choose *More info*, then *Run anyway*. A window with your projects opens. Under *New project* choose *Empty 2D*, write `runner` as its name and press *Create project*.

The first start takes longer than later ones, because everything is prepared for your graphics card. If you see a start page with pictures of scenes, click the picture `start`.

## 2. Look around

| | |
|---|---|
| Middle, *Scene* | The game itself. Hold the right mouse button and pull to move the view, the wheel zooms |
| Left, *Hierarchy* | Everything that is in the scene, by name |
| *Inspector* | Everything about the thing that is selected |
| Triangle at the top | Plays the game, and stops it. F5 does the same |

Two keys help all the time: Ctrl+Z takes back what you did last, as often as you like, and Ctrl+S saves.

## 3. Ground, a gap and planks

Zoom out until you see most of the ground. Press T for the tool *Paint tiles*. Its choices appear at the left of the picture: how to paint, and below that what to paint with. The mouse over a picture tells you its name.

1. Choose *A rectangle* and the rubber, *Nothing: erases*. Drag over the ground, three tiles wide and down to its lower edge: that is the gap.
2. Choose *earth* and drag a block onto the ground some way behind the gap, four tiles wide and two high.
3. Choose *plank* and *A straight line*. Draw one line of four tiles in front of the gap, one empty tile above the ground, and another one behind the block, higher up.

Edges and corners of the earth come by themselves. The hero jumps through planks from below and stands on them. He jumps a little more than three tiles high, so build no step that is higher. Press Ctrl+S.

## 4. Somebody to play

Press W, which puts the tool for tiles away. In the panel *Files* at the bottom click *Prefabs*. A *prefab* is a ready thing that you can use as often as you like. Drag `hero` onto the ground at the left.

Press F5. Run with A and D or the arrow keys, jump with Space: a short press is a small jump. S lets you down through a plank. The view follows. Who falls into the gap begins again at the start. Shift+F5 stops the game, and everything stands where it stood before.

## 5. Coins

Coins can be painted like tiles. Press T, choose *With a brush* and the picture *Prefab coin*, the last one. Click where a coin shall be: two on the first planks, one above the gap, two on the planks at the end. Ctrl+Z takes back a wrong one.

## 6. The flag

Press W and drag `goal` from *Files* onto the ground at the right. Click the tab *Inspector*. Under *Goal* stands *Coins*: how many coins the flag asks for. Write `5` and press Enter. Whoever comes with fewer is told how many are missing.

## 7. Show how many

Open *Window* › *Screens*. Click the list *Screen* at the top and choose *Counter …*, call it `coins` and press Enter. That is all: it stands at the top right of the game and shows the number of coins. Press Ctrl+S.

## 8. Faster and higher

Click `hero` in the *Hierarchy* and look at the *Inspector*. Under *Hero* are two sliders. Set *Speed* to 8 and *Jump* to 3.6, press F5 and feel the difference. You can go on trying until it is right.

What these values do is written in `scripts/components/hero.luau`, short and with an explanation beside each step. You find it in the panel *Scripts*. You need not change it.

## 9. Play it

Press Ctrl+S, then F5. Collect all five coins and run to the flag: *You made it*, and after three seconds the level begins again.

## 10. Give it to somebody

Open *Window* › *Build*. *Only check* looks at every file and says *Everything is fine*, or lists what is wrong. *Build the game* then puts the finished game into the folder `dist` of your project, which can take a few minutes the first time. *Open its folder* shows it. This folder is all that others need.

## 11. Send it as a web page

In the same panel click the list *Result* and choose *A web page*.

*Try it in the browser* opens the game in your browser, only for you. *Stop the page* ends that. *Build the web page* makes the page for others: a folder and the same as one ZIP file, both in `dist`.

A double click on `index.html` shows no game, because a page has to come from a server. Two ways to one:

- Upload the ZIP file to a place for games, for example [itch.io](https://itch.io): make a new project there, choose *HTML* as its kind and mark the file as one that is played in the browser.
- Put the folder onto a web server of your own.

Then send the address. Whoever opens it needs a browser with WebGPU, such as a current Chrome or Edge. On a phone the page shows a stick and a button to jump. [A game in the browser](browser.md) says what else to know.

## Where to go from here

- Make the level longer: painting beyond the right edge makes the map larger. The view ends at the third number of `bounds` in `scenes/start.toml`, so make that one larger too.
- Change the pictures in `sprites/` and `tiles/` with any program for pictures. The game shows them as soon as you save.
- Add a pause or a first menu: [your first screen](first-screen.md).
- Enemies, doors, light and water in 2D: [2D games](2d.md).
- Begin with a finished small game and take it apart: `platformer2d` and `topdown2d` in the [kinds of games](kinds-of-games.md).
- Everything the editor can do is in [its manual](editor.md), also inside the editor with F1.
