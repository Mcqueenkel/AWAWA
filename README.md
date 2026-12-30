# AWAWA

A modified build of Hachimi Edge, the game mod for UM:PD. Windows, Steam version only.

## Download and install

1. Close the game.
2. Download `cri_mana_vpx.dll` from the [latest release](https://github.com/Mcqueenkel/AWAWA/releases/latest). If your browser warns about the file, choose **Keep**.
3. In Steam, right-click the game, then **Manage** → **Browse local files**. This opens the game folder.
4. Put `cri_mana_vpx.dll` in that folder, next to the game's `.exe` (not in a subfolder).
5. Start the game from Steam. Press the **Right Arrow** key in game to open the menu.

Already using Hachimi Edge or another Hachimi-based mod? Uninstall it first. Two copies at once will conflict.

## Update

Close the game and replace `cri_mana_vpx.dll` in the game folder with the one from the newest release.

## Uninstall

Close the game and delete `cri_mana_vpx.dll` from the game folder. To also remove settings, delete the `hachimi` folder next to it.

## Private server

AWAWA can connect the game to a private server such as [Uma PS](https://github.com/Mcqueenkel/Uma-PS). The server is a separate program; AWAWA does not include it. This is off by default.

1. Set up and start the server first (for Uma PS: `start-global.ps1` or `start-jp.ps1`).
2. In the AWAWA menu, open the settings, tick **Private server support (restart the game)** and save.
3. Restart the game. The menu now has a **Server redirect** section.
4. Under **Server address**, type the server's address and press **Apply**. The default is `https://127.0.0.1:8445` on Global and `https://127.0.0.1:8444` on JP, which is Uma PS on the same PC.
5. Tick **Use custom server**.

To go back to the official server, untick **Use custom server**. Change it at the title screen only after any download has finished, and don't close the game while it is downloading.

The settings are kept in `hachimi\redirect.cfg` in the game folder, separately for each game.

## License

[GNU GPLv3](LICENSE). AWAWA is modified from Hachimi Edge since 2026-10-27 (started from v0.33.1, now includes upstream changes up to v0.34.3). This repository is its source.
