gaypanel
========

![](resources/images/preview.png)

> gtk + wayland + panel. gaypanel.

An opinionated panel for Wayland.

## Why?

I saw that Quickshell was taking up too much RAM (and developing something it was just as hard as developing this) for my liking, and that Waybar was filled with AI slop. And also pretty much every other panel was filled with it too. Terrible! I forked Waybar out of spite and called it Gaybar, heh. But the source code *sucked*. I didn't wanna maintain *that*. Plus Waybar crashed all the time, yikes.

So I said "Fine, I'll drop my other projects to work on this". It didn't take too long!!

## What is this?

This is a opinionated panel for Wayland compositors using layer-shell. The widgets are... yeah, opinionated. Inspired by GNOME shell, but also by Quickshell configs I've been using (before I switched away because those got sloppified™). GOOD NEWS! Unlike GNOME shell you can customize pretty much everything else. Have a look at resources/style.css and resources/ui/panel.blp and configure it to your liking (as long as you know GTK's Blueprint and styles).

In the future I want to be able to make customizing this panel easier by maybe looking for a ~/.config/gaypanel folder and if there's a panel.blp and styles.css in there, it'll overwrite the panel/styles config. For now we'll have to roll with this since I have a lot of open ended projects and not enough time!!

### Why the word "panel" instead of a bar?

This is something I did just to differentiate this from projects like Waybar which just provide the top bar (and a few minimal widgets to display text). gaypanel contains a few opinionated widgets with dropdowns, which in other words, is like a bar plus like half of a kitchen sink for a full shell

## This looks cool, I want it

Ok! So! You're gonna need the following:
- NetworkManager
- Pipewire and WirePlumber (make sure you got wp-ctl)
- brightnessctl
- bluez
- Niri (for the niri workspaces widget. you can remove this but i didn't implement workspaces for another compositor since i don't use another compositor. uh)
- gtk4-layer-shell
- gtk4
- blueprint-compiler
- libadwaita
- power-profiles-daemon or something else that provides power profiles like tuned-ppd or tlp-ppd (optional)
- Rust

With all of these installed, you can run `cargo run --release` to run it or `cargo build --release` to build it.

## I wanna contribute!

First of, OH MY GOD A CONTRIBUTOR I NEVER HAD ONE OF THOSE
Second, a few things to note:
- I said this a million times before but NO AI. thanks
- I am stupid. Please be patient!
- I use this myself so I might not like a design decision proposed in your PR because uh, I use it. I don't know what this looks like, so I can't give an example, but I wanted to leave it as a disclaimer

## TODO:

### fixing stuff
- maybe the system controls widget should have an option to show battery percentage in the bar indicator
- the sliders are really janky!
  - i would love love LOVE to use dbus to talk to wireplumber/brightness but i can't
    - also to change brightness off dbus i have to use systemd-logind and systemd is ai bullshit so fuck them royally
      - so i guess we're just stuck with the brightness being a bit janky? i wish there was an easy way to at least monitor /sys/class/backlight/*/brightness without pulling in ANOTHER fucking rust library holy fuck
    - like i can't find any wireplumber dbus library... i might just implement it myself with zbus. i hate the jankiness of that slider

### future stuff
- System tray widget (look at the niri widget to see how to update only on certain events)
- Notifications/MPRIS widget
  - also do you all want like there to be a separate mpris widget because i'm thinking of merging these and sticking mpris controls in the notifs dropdown
