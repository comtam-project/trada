{
  description = "Dev environment";
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  };

  outputs = { nixpkgs }:
  let
     system = "x86_64-linux";
     pkgs = nixpkgs.legacyPackages.${system};
  in
  {
     devShells.${system}.default = pkgs.mkShell {
       nativeBuildInputs = with pkgs; [
         pkg-config
       ];

       buildInputs = with pkgs; [
          openssl
       ];

       env = {
          OPENSSL_DIR = "${pkgs.openssl.dev}";
          OPENSSL_LIB_DIR = "${pkgs.openssl.out}/lib";
          OPENSSL_INCLUDE_DIR = "${pkgs.openssl.dev}/include";
       };
     };
  };
}
