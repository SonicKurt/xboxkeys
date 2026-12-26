// Emulators that can be added with one click. The file names come from their downloads, and older
// versions of some have other names.
export interface Emulator {
  name: string;
  system: string;
  programs: string[];
}

export const emulators: Emulator[] = [
  { name: "ares", system: "Many systems", programs: ["ares.exe"] },
  { name: "Azahar", system: "Nintendo 3DS", programs: ["azahar.exe"] },
  { name: "BizHawk", system: "Many systems", programs: ["EmuHawk.exe"] },
  { name: "bsnes", system: "Super Nintendo", programs: ["bsnes.exe"] },
  { name: "Cemu", system: "Wii U", programs: ["Cemu.exe"] },
  { name: "Cxbx-Reloaded", system: "Xbox", programs: ["cxbx.exe"] },
  { name: "Dolphin", system: "GameCube and Wii", programs: ["Dolphin.exe"] },
  {
    name: "DuckStation",
    system: "PlayStation",
    programs: ["duckstation-qt-x64-ReleaseLTCG.exe", "duckstation-qt-ARM64-ReleaseLTCG.exe"],
  },
  { name: "Eden", system: "Nintendo Switch", programs: ["eden.exe"] },
  { name: "FinalBurn Neo", system: "Arcade", programs: ["fbneo.exe", "fbneo64.exe"] },
  { name: "Flycast", system: "Dreamcast, Naomi and Atomiswave", programs: ["flycast.exe"] },
  { name: "Kega Fusion", system: "Genesis and Mega Drive", programs: ["Fusion.exe"] },
  { name: "MAME", system: "Arcade", programs: ["mame.exe", "mame64.exe"] },
  { name: "Mednafen", system: "Many systems", programs: ["mednafen.exe"] },
  { name: "melonDS", system: "Nintendo DS", programs: ["melonDS.exe"] },
  { name: "Mesen", system: "Many systems", programs: ["Mesen.exe"] },
  { name: "mGBA", system: "Game Boy Advance", programs: ["mGBA.exe", "mgba-sdl.exe"] },
  { name: "PCSX2", system: "PlayStation 2", programs: ["pcsx2-qt.exe", "pcsx2.exe"] },
  {
    name: "PPSSPP",
    system: "PlayStation Portable",
    programs: ["PPSSPPWindows64.exe", "PPSSPPWindows.exe", "PPSSPPWindowsARM64.exe"],
  },
  { name: "Project64", system: "Nintendo 64", programs: ["Project64.exe"] },
  { name: "redream", system: "Dreamcast", programs: ["redream.exe"] },
  { name: "RetroArch", system: "Many systems", programs: ["retroarch.exe"] },
  { name: "RMG", system: "Nintendo 64", programs: ["RMG.exe"] },
  { name: "RPCS3", system: "PlayStation 3", programs: ["rpcs3.exe"] },
  { name: "Ryujinx", system: "Nintendo Switch", programs: ["Ryujinx.exe"] },
  { name: "shadPS4", system: "PlayStation 4", programs: ["shadPS4.exe"] },
  { name: "simple64", system: "Nintendo 64", programs: ["simple64-gui.exe"] },
  { name: "Snes9x", system: "Super Nintendo", programs: ["snes9x-x64.exe", "snes9x.exe"] },
  { name: "Stella", system: "Atari 2600", programs: ["Stella.exe"] },
  { name: "Supermodel", system: "Sega Model 3", programs: ["Supermodel.exe"] },
  { name: "VisualBoyAdvance-M", system: "Game Boy Advance", programs: ["visualboyadvance-m.exe"] },
  { name: "Vita3K", system: "PlayStation Vita", programs: ["Vita3K.exe"] },
  { name: "Xemu", system: "Xbox", programs: ["xemu.exe"] },
  { name: "Xenia", system: "Xbox 360", programs: ["xenia.exe", "xenia_canary.exe", "xenia_edge.exe"] },
];
