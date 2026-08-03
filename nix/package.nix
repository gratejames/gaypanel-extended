{
  rustPlatform,
  lib,
  pkgs,
  revision,
  ...
}:
rustPlatform.buildRustPackage {
  pname = "gaypanel";
  version = revision;

  src = lib.cleanSource ../.;
  cargoLock = {
    lockFile = ../Cargo.lock;
    allowBuiltinFetchGit = true;
  };

  postPatch = ''
         substituteInPlace src/widgets/window.rs \
    --replace-fail 'Command::new("blueprint-compiler")' 'Command::new("${lib.getExe pkgs.blueprint-compiler}")'
  '';

  nativeBuildInputs = with pkgs; [
    pkg-config
    blueprint-compiler
  ];

  buildInputs = with pkgs; [
    dbus
    gobject-introspection
    gdk-pixbuf
    pango
    gtk4
    gtk4-layer-shell
    libadwaita
    alsa-lib
    libxkbcommon
  ];

  meta = {
    description = "An opinionated panel for Wayland compositors";
    homepage = "https://codeberg.org/pastthepixels/gaypanel/src/branch/main";
    license = lib.licenses.gpl3;
    mainProgram = "gaypanel";
  };
}
