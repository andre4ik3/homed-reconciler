{ config, pkgs, lib, ... }:

let
  cfg = config.services.homed;

  # inherit (cfg.reconciler) package;
  package = pkgs.callPackage ./package.nix { };

  userModule = lib.types.submodule ({ name, ... }: {
    options = {
      userName = lib.mkOption {
        type = lib.types.str;
        default = name;
        defaultText = "‹name›";
        description = ''
          The name of this user. It must be unique and may not be changed.
        '';
      };

      adopt = lib.mkOption {
        type = lib.types.bool;
        default = false;
        example = true;
        description = ''
          Whether to adopt existing systemd-homed users of a matching username.
        '';
      };

      # === Regular === #

      realName = lib.mkOption {
        type = lib.types.nullOr lib.types.str;
        default = null;
        example = "First Last";
        description = "The full name of this user.";
      };

      emailAddress = lib.mkOption {
        type = lib.types.nullOr lib.types.str;
        default = null;
        example = "firstlast@example.com";
        description = "The email address of this user.";
      };

      location = lib.mkOption {
        type = lib.types.nullOr lib.types.str;
        default = null;
        example = "Floor 5, Room 123";
        description = "The physical location of this user.";
      };
    };
  });
in

{
  options.services.homed = {
    reconciler = {
      enable = lib.mkEnableOption "homed-reconciler";
      # package = lib.mkPackageOption pkgs "whatever" { }; # TODO
    };

    users = lib.mkOption {
      type = lib.types.attrsOf userModule;
      default = { };
      description = "Users to manage.";
    };
  };

  config = lib.mkIf (cfg.enable && cfg.reconciler.enable) {
    # Includes the template `homed-reconciler@.service` unit
    systemd.packages = [ package ];

    # Convert list of managed users to list of templated services
    systemd.services = let
      users = lib.attrValues cfg.users;
      services = lib.map (user: let
        record = pkgs.writeText "record.json" (builtins.toJSON user);
      in lib.nameValuePair "homed-reconciler@${user.userName}" {
        enable = true;
        overrideStrategy = "asDropin";
        environment.RECONCILER_RECORD = record;
        wantedBy = [ "systemd-homed.service" ];
      }) users;
    in lib.listToAttrs services;
  };
}
