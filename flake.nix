{
  inputs = {
    nixpkgs.follows = "chips/nixpkgs";
    # various, usually obscure, programs that are missing from nixpkgs
    nixpkgs-staging.url = "github:jasonrm/nixpkgs-staging";

    chips = {
      url = "github:jasonrm/nix-chips";
      inputs.nixpkgs-staging.follows = "nixpkgs-staging";
    };

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs @ {
    chips,
    rust-overlay,
    ...
  }:
    chips.lib.mkFlake {
      inherit inputs;
      sources.devShells = ./nix/devShells;
      nixpkgs.overlays = [
        rust-overlay.overlays.default
      ];
    };
}
