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
        nodejs
        playwright-test
      ];
      environment = [
        "PLAYWRIGHT_BROWSERS_PATH=${pkgs.playwright-driver.browsers}"
        "PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=true"
        "NODE_PATH=${pkgs.playwright-test}/lib/node_modules"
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
    programs.taskfile.config.tasks = {
      docs = {
        desc = "Watch and rebuild the docs site";
        cmds = [
          "${config.programs.rust.toolchainOutput}/bin/cargo lambda watch --package bluth_docs {{.CLI_ARGS}}"
        ];
      };
      e2e = {
        desc = "Run Playwright E2E tests against bluth_docs";
        cmds = [
          "${pkgs.playwright-test}/bin/playwright test --config e2e/playwright.config.ts {{.CLI_ARGS}}"
        ];
      };
    };
  };
}
