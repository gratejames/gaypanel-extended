{
  pkgs,
  ...
}:
pkgs.mkShell {
  buildInputs = with pkgs; [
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
