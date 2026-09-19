{
  revision,
  rustPlatform,
  lib,
  pkg-config,
  blueprint-compiler,
  makeWrapper,
  dbus,
  gobject-introspection,
  gdk-pixbuf,
  pango,
  gtk4,
  gtk4-layer-shell,
  libadwaita,
  alsa-lib,
  libxkbcommon,
  libressl
}:
rustPlatform.buildRustPackage {
  pname = "gaypanel";
  version = revision;

  src = lib.cleanSource ./.;
  cargoLock = {
    lockFile = ./Cargo.lock;
    allowBuiltinFetchGit = true;
  };

  nativeBuildInputs = [
    pkg-config
    blueprint-compiler
    makeWrapper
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
    libxkbcommon
    libressl
  ];

  postInstall = ''
    wrapProgram $out/bin/gaypanel --prefix PATH : ${lib.makeBinPath [ blueprint-compiler ]}
  '';

  meta = {
    description = "An opinionated panel for Wayland compositors";
    homepage = "https://codeberg.org/pastthepixels/gaypanel/src/branch/main";
    license = lib.licenses.gpl3Only;
    mainProgram = "gaypanel";
  };
}
