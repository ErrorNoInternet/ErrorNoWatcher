{
  craneLib,
  pkgs,
}:
craneLib.buildPackage {
  pname = "errornowatcher";
  version = "0.2.0";

  src = craneLib.cleanCargoSource ./.;

  nativeBuildInputs = with pkgs; [
    clang
    mold
    pkg-config
  ];

  buildInputs = [
    (pkgs.luajit.overrideAttrs (old: {
      postPatch = (old.postPatch or "") + ''
        substituteInPlace src/vm_x64.dasc --replace-fail \
          "// nresults returned in eax (RD)." \
          $'mov RDd, RDd\t\t\t// nresults returned in eax (RD).'
      '';
    }))
  ];
}
