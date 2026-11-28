{
  pkgs,
  config,
  ...
}: {
  config = {
    devShell = {
      contents = with pkgs; [
        cargo-release
        cargo-lambda
      ];
    };
    programs.rust = {
      enable = true;
      toolchain = pkgs.rust-bin.stable.latest.default.override {
        extensions = [
          "rust-src"
          "rust-analyzer"
        ];
      };
    };
    programs.taskfile.config.tasks.docs = {
      desc = "Watch and rebuild the docs site";
      cmds = [
        "${config.programs.rust.toolchainOutput}/bin/cargo lambda watch --package bluth_docs {{.CLI_ARGS}}"
      ];
    };
  };
}
