gaypanel
========

![](resources/images/preview.png)

![](resources/images/preview_2.png)

<small>*(Share your configs! I'd be happy to put up screenshots of them here.)*</small>

> **g**tk + w**ay**land + **panel**. **gaypanel**.

A panel for Wayland compositors.

## What is this?

This is a opinionated panel for Wayland compositors using layer-shell, made up of widgets inspired from GNOME Shell, ashell, Quickshell configs, and everything I've been using up to this point. It's lightweight, and you can configure pretty much everything with CSS and GTK's Blueprint format (see the wiki for more). gaypanel contains a few opinionated widgets with dropdowns, which in other words, is like a bar plus like half of a kitchen sink for a full shell.

## Why?

I saw that Quickshell was taking up too much RAM for my liking (and developing something with it was just as hard as developing this), and that Waybar was filled with AI slop. And also pretty much every other panel was filled with it too. Terrible! I forked Waybar out of spite and called it Gaybar, heh. But the source code *sucked*. I didn't wanna maintain *that*. Plus Waybar crashed all the time, yikes.

So I said "Fine, I'll drop my other projects to work on this". It didn't take too long!!

> [!NOTE]
> I think enough people have seen this and said "ew, it looks like GNOME" that I should probably say that it just uses GTK and its default configruation looks similar! It's intended to be highly configurable and themable by letting people mess with each bar's template file and stylesheet. If you do manage to make your config look different from the examples above, feel free to send a screenshot! I'd love to feature it!!

## This looks cool, I want it

Ok! So! You're gonna need the following:
- NetworkManager
- ALSA -- alsa-sys for building, pipewire-alsa as a runtime dependency
- bluez
- gtk4-layer-shell
- gtk4
- blueprint-compiler
- libadwaita
- Rust
- Adwaita icon theme (ex. https://archlinux.org/packages/extra/any/adwaita-icon-theme/), as a fallback for missing icons
- Optional: power-profiles-daemon or something else that provides power profiles like tuned-ppd or tlp-ppd
- Optional: Niri (for the Niri workspaces widget)

<details>
  <summary>Or, on your distro...</summary>
  
  on Alpine Linux:
  ```
  doas apk add gtk4-layer-shell-dev gtk4.0-dev blueprint-compiler libadwaita-dev alsa-lib-dev
  ```

  on Arch Linux:
  ```
  sudo pacman -S gtk4-layer-shell gtk4 blueprint-compiler libadwaita alsa-lib
  ```

  this doesn't install the Rust dependency, you have to install it with your distro's packaged Rust package or [Rustup](https://rustup.rs)
</details>

### Installing!
You can install gaypanel from the AUR - the package name is `gaypanel-git` - or from crates.io with `cargo install gaypanel`.

To have a complete shell, you'll need to install an application launcher like [fuzzel](https://codeberg.org/dnkl/fuzzel), screen locker like [gtklock](https://github.com/jovanlanik/gtklock) or [swaylock](https://github.com/swaywm/swaylock), and notification daemon, like [swaync](https://github.com/ErikReider/SwayNotificationCenter) or [mako](https://github.com/emersion/mako). For the power button to work, you'll want to install a program like [wleave](https://github.com/AMNatty/wleave) for it to call. You can change the command it runs when you click on it, but that's what I recommend.

### Building
With all of these installed and the repository cloned, you can run `cargo run --release` to run it or `cargo build --release` to build it.

## How do I do $THING
There's a wiki! Check it out documentation waow https://codeberg.org/pastthepixels/gaypanel/wiki 

If you have any questions feel free to reach out at spike@potatoe.ca by email.[^1]

[^1]: I used to have a Fediverse handle on here, but due to the Horrors of the internet I have decided to shut down my fediverse instance for a while. I actually respond to my emails! You can also go look [here](https://potatoe.ca/me.json) under the Contact section for more ways to contact me

## I wanna contribute!

Thanks for contributing!! The two main ways you can help out are by creating issues (feature requests/bug reports...) and PRs. Take a look at CONTRIBUTING.md for more...


## TODO:

### 0.2
- MPRIS widget
- Window name widget (use wlroots spec)
- wlroots workspaces widget
- get the mic indicator to only show when it's being used (bwaa i guess i need pipewire for that... or polling wpctl)

# Disclaimer

By using or contributing to this software, you agree that *trans rights are human rights*, *ACAB*, and that *hate has no place here*.
