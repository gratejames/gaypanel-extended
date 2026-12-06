gaypanel
========

![trans rights](https://img.shields.io/badge/-rights_btw-wtf?style=flat&label=trans&labelColor=5BCEFA&color=F5A9B8)
<a href="https://potatoe.ca/ethical-software"><img alt="ethical software" src="https://img.shields.io/badge/-software-wtf?style=flat&label=ethical&color=43c98b" /></a>

> **g**tk + w**ay**land + **panel**. **gaypanel**.

A panel for Wayland compositors.

![](resources/images/preview.png)

![](resources/images/preview_3.png)

<!-- ![](resources/images/preview_2.png) -->

<details>
  <summary>Or some more previews, submitted from users...</summary>

  ![](resources/images/preview_benjae.png)

  ![](resources/images/preview_Henry-Hiles.png) [(Config source)](https://git.federated.nexus/Henry-Hiles/nixos/src/branch/main/wrappers/desktop/gaypanel/default.nix)

  ![A panel configuration with floating islands that contain widgets. On the left is a workspaces widget, centered is a calendar and notification widget, and other the right is a networks and system controls widget](resources/images/preview_thestrike.png) [(Config source)](https://codeberg.org/thestrike/dotfiles/src/tag/islands/gaypanel/islands)
  
  <small>*(Share your configs! I'd be happy to put up screenshots of them here.)*</small>
</details>

## What is this fork?
This fork adds support for additional widgets in the menu
+ https://github.com/gratejames/catnip
+ https://github.com/gratejames/rot8

### Fork TODO
+ Make widgets hidden if service not active
+ Use a stream for rot8

## What is this?

This is a opinionated panel for Wayland compositors using layer-shell, made up of widgets inspired from GNOME Shell, ashell, Quickshell configs, and everything I've been using up to this point. The goal is to be:

- Lightweight
- Completely configurable
- Simple (e.g. in between Waybar and Quickshell)

## This looks cool, I want it

[![Packaging status](https://repology.org/badge/vertical-allrepos/gaypanel.svg)](https://repology.org/project/gaypanel/versions)

> [!NOTE]
> To have a complete shell, you'll need to install an application launcher like [fuzzel](https://codeberg.org/dnkl/fuzzel), screen locker like [gtklock](https://github.com/jovanlanik/gtklock) or [swaylock](https://github.com/swaywm/swaylock), and notification daemon, like [swaync](https://github.com/ErikReider/SwayNotificationCenter) or [mako](https://github.com/emersion/mako).

### Nix
There's a flake available in this repository! so you can either run it:
```shell
nix run git+https://codeberg.org/pastthepixels/gaypanel.git
```
Or add it to your flake:
```nix
gaypanel = {
	url = "git+https://codeberg.org/pastthepixels/gaypanel.git";
	inputs.nixpkgs.follows = "nixpkgs";
};
```

You can then use the included overlay or directly install the package.

## Building

### Dependencies
- gtk4 >= 4.20 (build/runtime, dynamically linked)
- libadwaita >= 1.8 (build/runtime, dynamically linked)
- blueprint-compiler (build/runtime, reads configs)
- rust >= 1.92.0
- gtk4-layer-shell
- alsa-sys
- xkbcommon
- openssl (build/runtime, for downloading mpris covers)
- Runtime: NetworkManager (SystemControlsWidget)
- Runtime: bluez (SystemControlsWidget)
  - this doesn't mean you need a bluetooth device, you just need bluez
- Runtime (recommended): [adwaita icon theme](https://archlinux.org/packages/extra/any/adwaita-icon-theme/), as a fallback for missing icons
- Runtime (optional): power-profiles-daemon/tuned-ppd/tlp-ppd (SystemControlsWidget)

<details>
  <summary>Or, on your distro...</summary>
  
  on Alpine Linux:
  ```
  apk add gtk4-layer-shell-dev gtk4.0-dev blueprint-compiler libadwaita-dev alsa-lib-dev libxkbcommon-dev openssl
  ```

  on Arch Linux:
  ```
  pacman -S gtk4-layer-shell gtk4 blueprint-compiler libadwaita alsa-lib libxkbcommon openssl
  ```

  to install Rust, use [Rustup](https://rustup.rs)
</details>

### Compiling
With all dependencies installed and the repository cloned, you can run `cargo run --release` to run it or `cargo build --release` to build it. On musl libc systems, you should use the Rust package that comes with your distribution, or build with the environment variable `RUSTFLAGS="-C target-feature=-crt-static"`, due to a bug in the compiler.

On Nix, you should be able to use `nix run` and `nix build`, or use the development shell (`nix develop`) and use the instructions mentioned above.

## How do I do $THING
There's a wiki! Check it out documentation waow https://codeberg.org/pastthepixels/gaypanel/wiki 

If you still, don't know how to do something feel free to reach out at spike@potatoe.ca.

If you found a bug (something doesn't work as documented, or the panel crashes) you can open a bug report, or a feature request if the bar doesn't work like how you want it to.

## I wanna contribute!

Thanks for contributing!! The two main ways you can help out are by creating issues (feature requests/bug reports...) and PRs. Take a look at CONTRIBUTING.md for more...

## TODO:

### Future versions
- MPRIS widget
- Window name widget (use wlroots spec)
- Taskbar? (depends if there's a wayland spec for that lol)
- Pipewire support without ALSA
  - Get the mic indicator to only show when it's being used
- Eliminate all unwrap() calls; handle errors; use eprintln!

---

# Disclaimer

- By using or contributing to this software, you agree that *trans rights are human rights*, *ACAB*, and that *hate has no place here*.
- "I love this software but [can you spend a lot of effort and time](https://xkcd.com/1425/), without compensation, on this feature I want?"
  - **No.**
- This software is writen by and for a community. Treat all contributors with patience and respect.


# Another Disclaimer

hey! thank you for reading this. i write software like this out of my free time for myself and my close friends. i am a disabled trans person and i am running on negative spoons. please understand that i don't have the energy to respond to everything, or sometimes, anything, i have my own ideas and direction for this, and i am trying my best.

considering that i am banned from online payment processors because their facial recognition software breaks for trans people, if you like this software, the best thing you can do is

 - learn how it works and contribute (if you're a dev)
 - report bugs (i get overwhelmed from high volumes of issues so please be patient)
 - just reading and understanding this means a lot to me

thank you

~ spike
