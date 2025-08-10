{
  rustPlatform,
}:

rustPlatform.buildRustPackage {
  pname = "homed-reconciler";
  version = "0.1.0";

  src = ./.;

  cargoLock.lockFile = ./Cargo.lock;

  postPatch = ''
    substituteInPlace "lib/systemd/system/homed-reconciler@.service" \
      --replace-fail "@out@" "$out"
  '';

  postInstall = ''
    cp -r lib $out/
  '';
}
