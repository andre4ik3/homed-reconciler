{
  rustPlatform,
}:

rustPlatform.buildRustPackage {
  pname = "homed-reconciler";
  version = "0.1.0";

  src = ./.;

  cargoLock = {
    lockFile = ./Cargo.lock;
    outputHashes = {
      "varlink-11.0.1" = "sha256-E2YqBsyCNNvgeoxwvhHOglNeHphs+Cnz28ODYmgskPI=";
    };
  };

  postPatch = ''
    substituteInPlace lib/systemd/system/*.service \
      --replace-fail "@out@" "$out"
  '';

  postInstall = ''
    cp -r lib $out/
  '';
}
