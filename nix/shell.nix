{
  dbus,
  gobject-introspection,
  gdk-pixbuf,
  pango,
  gtk4,
  gtk4-layer-shell,
  libadwaita,
  alsa-lib,
  blueprint-compiler,
  mkShell,
  cargo,
  rustc,
  ...
}:
mkShell {
  buildInputs = [
    cargo
    rustc
    dbus
    gobject-introspection
    gdk-pixbuf
    pango
    gtk4
    gtk4-layer-shell
    libadwaita
    alsa-lib
    blueprint-compiler
  ];

  shellHook = ''
  '';
}
