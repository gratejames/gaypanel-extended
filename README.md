gaypanel
========

![](resources/images/preview.png)

> gtk + wayland + panel. gaypanel.

An opinionated panel for Wayland.

## Why?

I saw that Quickshell was taking up too much RAM for my liking (and developing something with it was just as hard as developing this), and that Waybar was filled with AI slop. And also pretty much every other panel was filled with it too. Terrible! I forked Waybar out of spite and called it Gaybar, heh. But the source code *sucked*. I didn't wanna maintain *that*. Plus Waybar crashed all the time, yikes.

So I said "Fine, I'll drop my other projects to work on this". It didn't take too long!!

## What is this?

This is a opinionated panel for Wayland compositors using layer-shell. The widgets are... yeah, opinionated. Inspired by GNOME shell, but also by Quickshell configs I've been using (before I switched away because those got sloppified™). GOOD NEWS! Unlike GNOME shell you can customize pretty much everything else. Have a look at resources/style.css and resources/ui/panel.blp and configure it to your liking (as long as you know GTK's Blueprint and styles).

In the future I want to be able to make customizing this panel easier by maybe looking for a ~/.config/gaypanel folder and if there's a panel.blp and styles.css in there, it'll overwrite the panel/styles config. For now we'll have to roll with this since I have a lot of open ended projects and not enough time!!

### Why the word "panel" instead of a bar?

This is something I did just to differentiate this from projects like Waybar which just provide the top bar (and a few minimal widgets to display text). gaypanel contains a few opinionated widgets with dropdowns, which in other words, is like a bar plus like half of a kitchen sink for a full shell

## This looks cool, I want it

Ok! So! You're gonna need the following:
- NetworkManager
- ALSA -- alsa-sys for building, if you have pipewire install pw-alsa
- bluez
- gtk4-layer-shell
- gtk4
- blueprint-compiler
- libadwaita
- Rust
- Adwaita icon theme (ex. https://archlinux.org/packages/extra/any/adwaita-icon-theme/), as a fallback for missing icons
- Optional: power-profiles-daemon or something else that provides power profiles like tuned-ppd or tlp-ppd
- Optional: Niri (for the Niri workspaces widget)

### Installing!
You can install gaypanel from the AUR - the package name is `gaypanel-git` - or from crates.io with `cargo install gaypanel`.

### Building
With all of these installed and the repository cloned, you can run `cargo run --release` to run it or `cargo build --release` to build it.

## How do I do $THING
There's a wiki! Check it out documentation waow https://codeberg.org/pastthepixels/gaypanel/wiki 

If you have any questions feel free to reach out at spike@potatoe.ca by email.[^1]

[^1]: I used to have a Fediverse handle on here, but due to the Horrors of the internet I have decided to shut down my fediverse instance for a while. I actually respond to my emails! You can also go look [here](https://potatoe.ca/me.json) under the Contact section for more ways to contact me

## I wanna contribute!

First of, OH MY GOD A CONTRIBUTOR I NEVER HAD ONE OF THOSE
Second, a few things to note:
- I said this a million times before but NO AI. thanks
- I am stupid. Please be patient!
- I use this myself so I might not like a design decision proposed in your PR because uh, I use it. I don't know what this looks like, so I can't give an example, but I wanted to leave it as a disclaimer

## TODO:

### 0.2
- MPRIS widget
- Window name widget (use wlroots spec)
- wlroots workspaces widget
- get the mic indicator to only show when it's being used (bwaa i guess i need pipewire for that... or polling wpctl)

# Disclaimer

By using or contributing to this software, you agree that *trans rights are human rights*, *ACAB*, and that *hate has no place here*.
