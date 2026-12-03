{
  perSystem =
    {
      config,
      self',
      ...
    }:
    let
      hooks = config.pre-commit.settings.enabledPackages;
      formatters = builtins.attrValues config.treefmt.build.programs;
      packages = with self'.packages; [
        rust-analyzer
        stdenv.cc
        cargo
        rustc
        git
        act
      ];
    in
    rec {
      devShells.default = devShells.development;
      devShells.development = self'.packages.default.overrideAttrs (old: {
        inherit (config.pre-commit) shellHook;
        nativeBuildInputs = (builtins.concatLists [
          (old.nativeBuildInputs or [ ])
          formatters
          packages
          hooks
        ]);
      });
    };
}
