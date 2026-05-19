{
  rustPlatform,
  pkg-config,
  dbus,
  fetchgit,
  lib,
  gobject-introspection,
  gdk-pixbuf,
  pango,
  gtk4,
  gtk4-layer-shell,
  libadwaita,
  alsa-lib,
  blueprint-compiler,
  ...
}:
rustPlatform.buildRustPackage {
  pname = "gaypanel";
  version = "0.1.0";

  src = lib.cleanSource ../.;
  cargoLock = {
    lockFile = ../Cargo.lock;
    allowBuiltinFetchGit = true;
  };

  postPatch = ''
         substituteInPlace src/widgets/window.rs \
    --replace-fail 'Command::new("blueprint-compiler")' 'Command::new("${blueprint-compiler}/bin/blueprint-compiler")'
  '';

  nativeBuildInputs = [
    pkg-config
    blueprint-compiler
  ];

  buildInputs = [
    dbus
    gobject-introspection
    gdk-pixbuf
    pango
    gtk4
    gtk4-layer-shell
    libadwaita
    alsa-lib
  ];

  meta = {
    description = "An opinionated panel for Wayland compositors";
    homepage = "https://codeberg.org/pastthepixels/gaypanel/src/branch/main";
    license = lib.licenses.gpl3;
    mainProgram = "gaypanel";
  };
}
