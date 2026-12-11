# LarpCity (`larp`)

[English](README.md) | **繁體中文**

## Larp-jason · AMD 交換鏈

Larp-jason 是以 LarpCity `v1.3.0-amd` 為基礎的社群分支。此分支為 FSR 畫格生成新增選用的 AMD FidelityFX 交換鏈畫格配速功能。

### FSR 建議設定

在 Windows 使用支援的 Radeon 顯示卡與 SDR 輸出時，若要用 FSR 補幀，建議到 F10 將 **幀生成器** 選為 **FSR**（AMD）、**幀生成** 設為 **2×**，並在 **FSR 補幀節奏** 選 **AMD 交換鏈**。更改配速後重啟遊戲。經典選單在 **畫面**，新版選單在 **影格**。

預設仍使用 Larp 配速。已在 RX 9070 XT 上以 FSR 2× 進行遊戲內測試。參考 [上游 LarpCity 專案](https://github.com/larpcity/larp)及 [larp-amd 4.6.1 參考版本](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1)。

### FSR 畫格生成預設版本

本分支的 AMD 畫格生成改為優先使用 **FSR 4.0.2**。`LARP_FSR_FG_VERSION` 未設定、空白或為 `default` 時，會優先選擇執行階段提供的 4.0.2；仍可手動指定 `3.1` 或其他可用版本。若指定的供應器不可用或初始化失敗，保留既有的退回機制。預設配速方式仍為 Larp；選用 AMD 配速時，維持相容的 3.1 交換鏈供應器，它與畫格生成供應器是不同元件。

Windows 發布套件可在 `options.ini` 設定 `fsr_fg_version = 4.0.2`（使用更新後的原始碼編譯版本時，也可使用 `default`），更改後須重新啟動遊戲。發布套件的 `bin/launch.ps1` 與 `options.ini` 未納入此原始碼分支追蹤；本次原始碼修改不會自動更新既有發布的執行檔。

### 遊戲實測結果（作者回報）

測試版本為原本以 `v1.3.0-amd` 為基礎的 AMD 交換鏈版本。

| 測試環境 | 規格 |
|---|---|
| 顯示卡 | AMD Radeon RX 9070 XT（16 GB VRAM） |
| 處理器 | AMD Ryzen 7 9850X3D |
| 記憶體 | 32 GB DDR5 |
| 作業系統 | Windows |

| FSR 升頻模式 | 遊戲內觀察 FPS |
|---|---|
| 超級效能（Ultra Performance） | 穩定 80 FPS 以上，最高 145 FPS |
| 品質（Quality） | 60–80 FPS |

- 約 5 小時遊戲實測期間未發生崩潰。
- 測試配置可使用 FSR 4.0。
- 根據作者遊戲實測觀察，FSR 4.0.2 相較 FSR 3.1 約高出 10–20 FPS，且畫面沒有太多可見雜訊。
- 使用 FSR 超級效能模式並開啟 FSR 4.0 畫格生成後，室內可達 135 FPS 以上，室外穩定維持 80 FPS 以上；作者實測期間完全未察覺畫面撕裂。

以上為作者回報的遊戲實測觀察，並非與 Larp 配速進行控制變因的 A/B 效能測試。此處尚未記錄輸出解析度、驅動版本、FPS 測量方式與 1% Low。可使用 FSR 4.0 不代表畫格生成供應器本身為 4.0 版。移植至 `v1.3.1-amd-rc.4` 的版本仍須另行編譯及遊戲驗證。


---

[![CI](https://github.com/larpcity/larp/actions/workflows/ci.yml/badge.svg)](https://github.com/larpcity/larp/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/larpcity/larp?label=latest%20stable)](https://github.com/larpcity/larp/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

**LarpCity** 是 [VIctory](https://github.com/Marvisak/VIctory) 的修改版本，提供相容層，讓使用者以自行提供的檔案在 Windows 原生執行 Xbox Series 遊戲。LarpCity 是獨立專案，與作為基礎的 CNF 原始 `larp`（CNF-Larp，見[致謝](#credits-contributors--license)）及其他分支（`larp-amd`、`VIda-LARP`、`larp-amd-linux`、Darner 等）不同。目前版本會在視窗標題列的遊戲名稱後顯示 `LarpCity vX.Y.Z`（v1.2.4 之前顯示 `larp NN fps`，沒有版本號；自行編譯則顯示 `LarpCity dev`），啟動時也會寫入 `LarpCity ... larp build vX.Y.Z` 日誌。程式與檔案名稱維持原樣：`larp.exe`、`Larp\` 資料夾、`settings.ini` 及所有 `LARP_*` 變數。

**此儲存庫不包含遊戲檔案、程式碼或素材。** 你必須自行擁有遊戲。本專案與遊戲開發商或發行商無隸屬關係，也未獲其背書。

> **問題、存檔與設定協助：** 請使用 [GitHub Discussions（問答）](https://github.com/larpcity/larp/discussions) 或加入 [Fluxer](https://fluxer.gg/AIsq2bg7)（GitHub Issues 僅供附上 `zip-logs` 的錯誤回報）。
>
> **想協助審查或貢獻？** 請閱讀 [CONTRIBUTING.md](CONTRIBUTING.md) 與 [維護者及問題分類招募（#909）](https://github.com/larpcity/larp/discussions/909)。
>
> **Radicle P2P 鏡像（GitHub 無法使用時的備援）：** `rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn` — 透過 [app.radicle.xyz](https://app.radicle.xyz/nodes/iris.radicle.xyz/rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn) 瀏覽，或以 `rad clone rad:z2nvNqdyYH5xcH1zYiBKDdUS7C2cn` / `git clone https://iris.radicle.xyz/z2nvNqdyYH5xcH1zYiBKDdUS7C2cn.git` 複製。

---

## 文件中心

| 指南 | 內容 |
|---|---|
| **[版本發布 — 該下載哪個？](docs/releases.md)** | 正式版與 AMD 頻道、FULL 與 UPDATE 壓縮檔、免重新編譯著色器更新、SHA-256 驗證 |
| **[設定、快速開始與存檔移轉](docs/setup-and-quickstart.md)** | `Larp\` 資料夾結構、`nv-profile`、VRAM 預設（`series-s` 與 `series-x`）、筆電內顯修正、存檔移轉、AmericasLauncher、[MFG Unlocker + Streamline](docs/setup-and-quickstart.md#6-mfg-unlocker-and-streamline-dlss-frame-generation) |
| **[疑難排解、結束代碼與崩潰偏移量](docs/troubleshooting-and-crashes.md)** | `-2005270523`、`-1073741819`（AMD）、`-1073740791`（`WaterTarget`）、`-2147483645`（`+0x3e42541`、`+0x247af2d` 等）的修正 |
| **[操作、鍵鼠、DualSense 與模組](docs/controls-and-input.md)** | Raw Input 滑鼠擷取、預設 PC 動作遊戲按鍵、自訂 [`controls.example.ini`](docs/controls.example.ini)、原生 DualSense USB/藍牙、`mods\` 載入器 |
| **[社群常見問題](docs/faq.md)** | RAM/FPS 改善原因（UMA）、光線追蹤與解析度預設、8 GB 顯示卡 5–10 分鐘崩潰修正、Profile Inspector 誤設 `victory.exe`、原始碼編譯 |
| **[CLI 與環境變數參考](docs/environment-variables.md)** | 所有 `larp.exe` 指令與 `LARP_*` 環境變數 |

---

## <a name="original-stock-source-vs-enhanced-fork"></a>CNF 原始版本與 LarpCity 強化版本

上游儲存庫保留了**未修改的原始 `larp`（`1c2a608`）**與 **LarpCity**（本文件所述的強化版本）：

| 版本 | 分支／發布 | 原始碼 ZIP |
|---|---|---|
| **LarpCity（建議）** | [`main`](https://github.com/larpcity/larp/tree/main) / [最新發布](https://github.com/larpcity/larp/releases/latest) | [下載 LarpCity 原始碼](https://github.com/larpcity/larp/archive/refs/heads/main.zip) |
| **CNF 原始 `larp`（`1c2a608`）** | [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) 分支 / `v1c2a608-stock-original` Git 標籤（封存，不在 Releases 頁面） | [下載原始版本原始碼](https://github.com/larpcity/larp/archive/refs/tags/v1c2a608-stock-original.zip) |

---

## 五步快速開始

> **最簡單的方式：** 從上游 [Releases](https://github.com/larpcity/larp/releases/latest) 下載 **FULL** ZIP（例如 `larp-v1.1.11-windows-nvidia-FULL.zip` 或 `-linux-proton-FULL.zip`；AMD Radeon 使用者選擇最新 `-amd` 預發布版，如 `v1.1.11-amd`）。完整套件包含可直接執行的 `Larp\` 資料夾（`configure.cmd`、`series-s.cmd`、`series-x.cmd`、`bin\larp.exe`、`bin\dlss\`、`bin\fsr\`、`bin\D3D12\`、`bin\shader-replace\`），不需要 CNF 基礎套件或其他分支的檔案。解壓縮後執行一次 `configure.cmd` 指向自己的遊戲資料夾，再執行 `series-x.cmd` / `series-s.cmd`。較小的 **UPDATE** ZIP（約 15.7 MB）僅適用於已有可運作 `Larp\` 資料夾的使用者，會替換 `bin\larp.exe`，保留存檔、設定及著色器快取。

1. **解壓縮 FULL ZIP**（更新時將 UPDATE ZIP 解壓縮覆蓋現有 `Larp\` 資料夾）。
2. **執行 `configure.cmd`**，選擇解包後的遊戲資料夾（含 `game_scarlett_master.exe` 及 `.rpf` 檔案）。
3. **NVIDIA 顯示卡 — 設定一次 Shader Heap。** 在檔案總管按住 Shift 並右鍵點擊包含 `configure.cmd` 的資料夾，選擇「複製為路徑」。以系統管理員身分開啟 Windows PowerShell，輸入 `cd -LiteralPath `（含空格），貼上帶引號的路徑後按 Enter，再執行：
   ```powershell
   .\bin\larp.exe nv-profile --mb 2048
   ```
   8–10 GB VRAM 顯示卡使用 `--mb 1024`。可在同一資料夾執行 `.\bin\larp.exe nv-profile` 確認設定。
4. **筆電／有內顯的 CPU：** 到 Windows 設定 > 系統 > 顯示器 > 圖形，新增 `Larp\bin\larp.exe`，設為「高效能」（獨立顯示卡）。
5. **透過 `series-s.cmd`（建議 8–12 GB VRAM）或 `series-x.cmd`（16 GB 以上 VRAM）啟動。** 等候視窗上方著色器編譯進度達 100%，編譯完成前鍵盤、滑鼠及控制器會暫停輸入。

---

## 常見問題快速自我診斷

完整資訊及暫存器／偏移量表見 [疑難排解與崩潰](docs/troubleshooting-and-crashes.md)。

| 症狀／錯誤 | 原因及修正 |
|---|---|
| **`exit -2005270523`**（載入畫面後 `0x887A0005`） | GPU 裝置移除。在 NVIDIA 上以系統管理員 PowerShell 執行 `& "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048`（或 `1024`）。8–12 GB 顯示卡使用 `series-s.cmd`，並在 `options.ini` 設定 `stream_budget = 2500`。 |
| **`exit -1073741819`**（AMD RX 9060 XT / 9070 / 9070 XT 的 `0xC0000005`） | 若著色器編譯時 `amdxc64.dll` 出錯，更新至 AMD Radeon [Test] 預發布版的最新 Windows AMD 套件，清除 `Larp\cache` 後重新啟動。見[版本頻道](docs/releases.md#channels)。 |
| **`exit -1073740791`**（`WaterTarget: no host copy`） | 使用了錯誤 GPU 或 VRAM 不足。Windows 圖形設定將 `Larp\bin\larp.exe` 設為高效能（修正筆電／內顯），用 `series-s.cmd` 啟動，並在 `options.ini` 設定 `stream_budget = 2000`。 |
| **`exit -2147483645`**（標題畫面後 `crashes.log` 出現 `+0x3e42541`） | 缺少材質資料庫。確認 `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf`（34,411,776 位元組）存在；不完整的遊戲檔案可能缺少 `graphics\` 子資料夾。 |
| **`exit -2147483645`**（`System Init`、Frame 0 時 `+0x247af2d`） | 自訂輸出解析度斷言失敗。[v4+](https://github.com/larpcity/larp/releases/latest) 已修正（透過舊版 UI 版面配置及 2 MiB 對齊 UI pool 大小，使 `2560x1440`、`1920x1080`、`1664x936`、`1280x720` 可正常啟動）。舊版可刪除 `settings.ini` 的 `resolution = ...`。 |
| **`Error: no replacement shaders: none of these folders exists`** | 在完整 Larp 套件外執行了 `larp.exe`。將其放在 `Larp\bin\`，與 `shader-replace\`、`dlss\`、`fsr\` 相鄰，透過 `series-s.cmd` / `series-x.cmd` 啟動。 |
| **啟動時鍵盤／滑鼠／控制器沒有反應** | 等候畫面上方管線編譯完成。DualSense／其他控制器使用者也應關閉 Steam 與 DS4Windows，避免搶占控制器。 |
| **找不到 `controls.ini`／如何轉移 Darner 存檔？** | `controls.ini` 為選用檔案，將 [`docs/controls.example.ini`](docs/controls.example.ini) 複製到 `Larp\controls.ini` 可自訂按鍵。存檔則須將 `saves\` 及 `storage\` 兩者都複製到 `Larp\data\7952987A\`（[指南](docs/setup-and-quickstart.md#4-migrating-game-saves-darner--victory--foxhound--larp)）。 |
| **電話通話缺少語音** | [`v2026.12.05-enhanced-v5`](https://github.com/larpcity/larp/releases/latest) 與後續版已修正，移植 `DECODE_CONVERT_OPUS` + `CONVERT_PCM` 取樣率轉換（`xapu.dll`）及 XMA2 overlap carry/resume（`acphal.dll`）。更新 `Larp\bin\larp.exe` 至最新版。 |

---

## 錯誤回報（`larp zip-logs`）

遇到上述未涵蓋的問題時，請產生日誌壓縮檔。分享前先檢查檔名及內容是否含個人資訊；工具會遮蔽文字中常見的 Windows 和 Linux 使用者資料夾路徑。

```powershell
& "C:\path\to\Larp\bin\larp.exe" zip-logs
```

在上游 [GitHub Issues](https://github.com/larpcity/larp/issues) 或 [Fluxer 社群](https://fluxer.gg/AIsq2bg7) 附上生成的 `Larp\logs\larp-logs-*.zip`，並提供 GPU、驅動程式版本、CPU、RAM 及啟動設定（`series-s` / `series-x`）。

---

## LarpCity 新增功能（截至 v1.1.11 / v1.1.11-amd）

### 近期版本重點

- **v1.1.11（原文所列正式版 — Windows NVIDIA + Linux/Proton；v1.1.7–v1.1.10 快取：NONE）：**
  - **常用繪製管線常駐（`drawn-pipelines.txt`）：** 只記錄實際繪製使用的圖形管線（熱路徑零鎖競爭，每 20 秒及結束時儲存），從第二次啟動起讓這些常用管線常駐，消除 16–32 GB RAM 電腦駕駛時首次使用的卡頓，無需 64 GB RAM。內建 Windows 4 GiB 提交記憶體餘裕防 OOM 保護、`LARP_PRELOAD=1` 跳過及 `LARP_KEEP_DRAWN_PIPELINES=0` 停用選項。
- **v1.1.11-amd（AMD Radeon 預發布測試版）：**
  - 包含 v1.1.9、v1.1.10、v1.1.11 的所有功能（`#819` 浮點 null UAV、`drawn-pipelines.txt`、FPS +12%、直接滑鼠視角、Series S 4K UI 上限、FSR 自動略過 TAA〔已撤回〕），以及：
  - **像素著色器 `WaveReadLaneFirst` heap 索引純量化（#906，Windows AMD：`LARP_HEAP_FIRST_LANE=1`）：** 針對 RDNA 2/3/4 殘留的 `0x887A0006` 低 VA view-heap 分頁錯誤（`#151`、`#636`、`#430`），不修改運算著色器。
  - **AMD `amdxc64.dll` 編譯器崩潰防護（#669，`LARP_COMPILER_GUARD=1`）：** 捕捉工作執行緒平行編譯存取違規（`#208`），將錯誤鍵記入 `warm-bad.txt`，替換工作執行緒，AMD 預設上限為 8 個。
  - **選用 AMD Radeon Anti-Lag 2（#671，`F10 -> antilag2` 或 `LARP_ANTILAG2=1`）**及僅限 Windows 的 `LARP_NO_LIVE_QUADS` 閘控（#1039），修正 RDNA 4 在 Linux/Proton 的彩虹玻璃／發光問題（`#1087`）。
- **v1.1.10（快取：NONE）：**
  - 鍵鼠預設開啟 1:1 直接滑鼠視角（`LARP_MOUSE_CAMERA=stick` 或 `0`/`off` 恢復右類比搖桿模擬）。
  - Series S 4K UI overlay 交換鏈上限（#1071）、Series X 簡寫低於 4K 預設與虛擬 HUD UI pool 修正（#1024）、DLSS/FSR/DittoSR 自動略過遊戲 TAA（#518，`LARP_KEEP_GAME_TAA=1` 退出；後已撤回，因遊戲使用 FidelityFX 路徑而非 TAA2，沒有第二次時間域處理可略過；`taa` 設為 `default` 會保留遊戲自身數值，`LARP_KEEP_GAME_TAA` 已移除）、Series S 模式 7→6 TAA2 備援及自動偵測 `dlss\`/`fsr\`（#444）、內建 RTX 40/50 MFG Unlocker `2x`–`6x`（#640）、F10 Streamline/larp FG 配速切換（#503）、選用已預熱圖形管線常駐（#915，`LARP_KEEP_GRAPHICS_PIPELINES=1`，64 GB 以上 RAM）、有上限的平行 DXC 編譯（#531），以及 14 項 CPU／記憶體／穩定性修正（`#768`、`#778`、`#805`、`#809`、`#911`、`#914`、`#934`、`#939`、`#940`、`#1095`、`#1096`、`#1106`、`#1111`、`#1127`）。
- **v1.1.9（快取：NONE）：**
  - RTX 3070 Ti A/B 實測：中位 FPS **+12%**（20.9 → 23.4）、p95 **-20%**（60.3 → 48.0 ms）、p99 **-21%**（66.6 → 52.7 ms）、最長尖峰 **-41%**（714.5 → 420.6 ms），來自每次提交一次的緩衝區上傳、AVX2 shadow 差異比對、無鎖 `RangeSet` 及 DirectStorage 暫存重用（`#926`、`#899`、`#820`、`#811`、`#827`、`#868`、`#866`）。
  - RTX 5090 / Blackwell 進入世界崩潰修正（#819，有型別的 null UAV 符合浮點通道格式）、8–12 GB VRAM 壓力緩解（#887、#641，`LARP_KEPT_MIPS_MB=512`）、過期 DLSS 歷史重設（#590）、選用 `LARP_REFLEX_SLEEP=0`（#871、#770）。
- **v1.1.8（快取：NONE）：**
  - 修正主機 RAM 持續洩漏（#795、#826）、每 5 秒卡頓（#464、#497）、音訊卡頓／爆音（#515、#860，`LARP_AUDIO_LOCK=1`）、混合 GPU 筆電自動選擇（#852）、DualSense R2 扳機卡住（#875）、240Hz+ DSC 無邊框（#804）；原生 `5120×1440`（#508）、可還原的 F10 效能預設（#824）、Linux/SteamOS/Proton（#755、#738、#720、#498）及 v1.1.8-amd live-quads 突破（#353、#430）。
- **v1.1.7：** Windows PSO blob 依驅動／顯示卡／PIX 隔離（#376）、NVIDIA 616.x 的 `ptxas` 40–139 GB OOM 洩漏修正（#249、#452）、依 RAM 調整 9/12 個管線工作執行緒（冷編譯約快 8%）及結束時寫入 blob、可設定 `LARP_PIPELINE_CACHE_DIR` / `pipeline_cache_dir`（#512）、MFG Unlocker 自動 Streamline 後端（#492、#438、#473）、每分鐘 `memory:` 診斷（#468）、Agility SDK 載入器（#139）、崩潰堆疊傾印／watchdog 開關（#140）、完整滑鼠按鈕對應、選用 Defender 快取排除 `.bat`。
- **v1.1.3–v1.1.6：** BRDF/LUT 遺漏修正（#335）、d16 整數 view 修正（#240）、各頻道雙 heap（1M + 2M）替換著色器（#227）、車輛自動回正與手煞車（#153）、即時超寬 HUD 位置／縮放（#296）、AMD 迴圈暫存器減量（#247）、跨頁著色器／讀回／熱路徑效能（#320、#301、#306）、`LARP_SKIP_INTRO`/`LARP_SKIP_BINK`（#309）、第 82 幀音訊鎖修正（#211）、BC7 材質解碼修正、原生 `3440×1440`、分頁式 F10 選單與即時控制編輯器、黑色地面圖塊及存檔安全修正。
- **v1.0.6–v1.1.2：** FULL 即用套件、FG 排除 UI/HUD、MVFG 任意 GPU 畫格生成、Streamline FG、DittoSR、直接 1:1 滑鼠視角與世界地圖滑鼠操作、第一人稱（`F7`）、wave64 stall-guard 重試、Wine/Proton 修正、電話 Opus/XMA2 音訊修正、自訂解析度（1440p/1080p/936p/720p）、水面馬賽克修正、長寬比左右黑邊及九語言 UI 在地化。

### 核心內建功能

- **11 種語言 UI（`--lang` / `LARP_LANGUAGE` / F10 語言選單）：** 英文、德文、法文、西班牙文、義大利文、波蘭文、巴西葡萄牙文、俄文、土耳其文、簡體中文、繁體中文。
- **完整鍵鼠與即時 F10 控制編輯器（`LARP_CONTROLS=auto|mnk|pad`）：** Raw Input 滑鼠視角、直接 1:1 視角、世界地圖滑鼠操作、完整滑鼠按鈕綁定、鍵盤駕駛切換、自訂 `controls.ini`。
- **原生 DualSense / DualSense Edge / DualShock 4 HID**（USB 與藍牙）：震動、燈條（`LARP_DS_LIGHTBAR`）、自適應扳機（`LARP_DS_TRIGGERS=1`）、PlayStation／PC 按鍵提示（`LARP_PROMPTS=auto|playstation|keys|xbox`）。
- **升頻與畫格生成：** DLSS、FSR、DittoSR、MVFG、NVIDIA Streamline FG（`LARP_FG_BACKEND=streamline`；啟用 `LARP_MFG_UNLOCKER=1` 且存在 Streamline 檔案時自動選擇）、Reflex、HDR10（`LARP_HDR=1`）、即時曝光滑桿及 `LARP_MFG_UNLOCKER=1`。倍率在 MFG Unlocker 選單（預設 Backspace）選擇，不只在 F10。見[設定指南](docs/setup-and-quickstart.md#6-mfg-unlocker-and-streamline-dlss-frame-generation)。
- **內建工具：** `larp nv-profile`（不需 Profile Inspector 即可自動設定 NVIDIA shader heap）、`larp zip-logs`（清理敏感資訊的日誌封裝工具）、啟動硬體／驅動程式建議、`mods\` DLL/ASI 載入器及 `LARP_TRAINER=1`。

---

## 從原始碼編譯

需求：Windows 10/11 x64、Rust（`stable`）、Visual Studio 2022 C++ Build Tools、Windows 10/11 SDK（`dxc.exe`）。

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable'
cargo test --workspace
cargo build --release -p larp
# 然後將 target\release\larp.exe 複製到 Larp\bin\ 資料夾！
```

### 在編譯位置直接執行

`cargo build --release -p larp` 產生 `target\release\larp.exe`，並將替換著色器編譯到 `target\shader-replace\`，執行檔能自動找到它們。其他執行階段檔案是可轉散布的 SDK 檔案，不在儲存庫內，而是隨 FULL 發布套件提供。將 `larp.exe` 複製至 FULL 套件的 `Larp\bin\` 即可取得所需檔案。若直接在編譯位置執行，需提供下列元件：

| 執行階段元件 | `larp.exe` 搜尋位置 | `target\release\larp.exe` 的設定方式 |
|---|---|---|
| 替換著色器 | `LARP_SHADER_REPLACE`，其次執行檔旁的 `shader-replace\`，最後編譯樹的 `target\shader-replace` | 不需設定，執行檔會自行找到 `target\shader-replace`（#1897）。若使用自訂 `CARGO_TARGET_DIR`，將 `LARP_SHADER_REPLACE` 指向該目錄下的 `shader-replace`。不要指向 `shaders\replace\`，其中為 HLSL 原始碼，所有檔案皆會被拒絕。 |
| Agility SDK（D3D12 runtime） | 執行檔旁 `D3D12\D3D12Core.dll` | 複製套件 `bin\D3D12\` 到 `target\release\D3D12\`，或從 NuGet [`Microsoft.Direct3D.D3D12` 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2) 的 `build\native\bin\x64\` 取出 `D3D12Core.dll` 與 `d3d12SDKLayers.dll`（`apps/larp/src/agility.rs` 要求的版本）。沒有時使用 Windows 自身 D3D12 runtime，記錄 `D3D12 runtime: asking Windows for SDK version ... (no D3D12\D3D12Core.dll beside larp.exe)`，並停用 byte-offset buffer views。 |
| DLSS | `LARP_DLSS_PATH`，其次執行檔旁的 `dlss\` | 將套件 `bin\dlss\` 複製至 `target\release\dlss\` 或設定 `LARP_DLSS_PATH`。 |
| FSR | `LARP_FSR_PATH`，其次執行檔旁的 `fsr\` | 將套件 `bin\fsr\` 複製至 `target\release\fsr\` 或設定 `LARP_FSR_PATH`。兩者皆無時不能使用 FSR。 |
| SDL3（控制器，選用） | `LARP_SDL_PATH` 指定資料夾，其次執行檔旁的 `SDL3.dll` | 發布套件未包含。若需使用 Switch Pro、8BitDo 或通用控制器，依[控制器指南第 3 節](docs/controls-and-input.md#3-other-controllers-via-sdl3-switch-pro-8bitdo-generic-bluetoothusb-pads) 從 SDL 官方 3.4.x 或更新 Windows x64 版本取得 `SDL3.dll`，放入 `target\release\` 或將 `LARP_SDL_PATH` 指向其資料夾。經 SDL 讀取的 DualSense 沒有自適應扳機及燈條效果。無 SDL 時，larp 自身後端透過 XInput 與 HID 讀取控制器；預設僅在未連接 XInput 控制器時讀取 PlayStation 控制器。`LARP_DUALSENSE=1` 同時讀取兩種，`LARP_DUALSENSE=0` 停用 PlayStation 控制器。 |

`larp.exe` 動態連結 Visual C++ runtime（匯入 `MSVCP140.dll` 與 `VCRUNTIME140.dll`）。若電腦未安裝 [Visual C++ 2015–2022 x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe)，程式無法啟動，請先安裝。

沒有 DLSS 或 FSR 資料夾時，沒有元件接管遊戲升頻器，遊戲會使用自身路徑；NVIDIA 在 `series-s` 下可能因此出現 3D 場景黑畫面（#81）。回報自行編譯版黑畫面前，先提供 `dlss\` 資料夾（或設定 `LARP_UPSCALER=dlss` 與 `LARP_DLSS_PATH`）。

從儲存庫根目錄以 PowerShell 啟動：

```powershell
$env:LARP_DLSS_PATH = 'C:\path\to\dlss'      # 含 nvngx_dlss.dll 的資料夾
$env:LARP_UPSCALER  = 'dlss'
& .\target\release\larp.exe run "C:\path\to\game_scarlett_master.exe" --execute --console series-s
```

PR 規則、CI 檢查及加入問題分類／審查團隊的方法請見 [CONTRIBUTING.md](CONTRIBUTING.md)。

---

## <a name="credits-contributors--license"></a>致謝、貢獻者與授權

### 上游基礎

- **CNF（`larp` commit `1c2a608`，`GPL-3.0-or-later`）** — 原始 `larp` 基礎完整保留於 [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) 分支。
- **[VIctory](https://github.com/Marvisak/VIctory)** — Marvisak 與貢獻者（`GPL-3.0-or-later`）。
- **[Darner](https://github.com/tyr0nsur/Darner)** 與貢獻者（`GPL-3.0-or-later`），提供 DualSense HID、按鍵提示、`nv-profile`、HDR10、曝光、AMD `amdxc64` 修正、電話音訊、直接滑鼠視角與 Z-ROX 控制器按住功能。
- **[XCL](https://github.com/ivall/xcl)** — ivall 與貢獻者（`GPL-2.0-only`），作為行為參考。

### 社群貢獻者與維護者
感謝所有透過 PR、除錯、DRED/RGD 擷取及硬體測試協助 LarpCity 的貢獻者：
- **核心審查者、GPU、著色器、記憶體與穩定性:** `@vanya890`, `@ZerefDragnee1l`, `@Kal0s-design`, `@weidana678-star`, `@snakeed`, `@erdtreefaithful`, `@yyc160`, `@kadiratesdev`, `@ambrosia-works`, `@Lakanya`, `@smacket-dev`, `@prikhi`, `@SteamEngineAmur`, `@ExzoTikStyle`, `@unluckiestly`, `@mikakod`, `@az1111mb`, `@HolyRoses`, `@DriifterSelf`, `@Logan1h`, `@iws322112`, `@rtho782`, `@kirksw`, `@talfour`, `@Sans0001010`, `@owsware`, `@Bud-Open`, **Mitto** (`drawn-pipelines.txt` 熱 PSO 常駐設計).
- **AMD RDNA 除錯、Live-Quads 突破與社群分支:** `@Dyll-Dot`, `@Skilletz-ttv`, `@Spo7ty`, `@iceboerg00` (`larp-amd`), `@Bov3rs` (`larp-amd`), `@Zelbrad` (`VIda-LARP`), `@StormicK` (`larp-amd-linux`), `@MrStuffnStuff` ([`MrStuffnStuff/larp-amd-linux`](https://github.com/MrStuffnStuff/larp-amd-linux)).
- **Linux / SteamOS / Proton:** `@cadae`, `@r32601366`.
- **控制、輸入、超寬螢幕、介面與在地化:** `@greedtv92`, `@IndianStalker`, `@Kassadd`, `@860776819`, `@Logard0`, `@Lynat1k`, `@Wraithstalker90`, `@H-Bole`, `@Magn-coder`, `@SheppardX`, `@Omnicrash`, `@compl3xity1337`.
- **Fluxer 社群管理員:** **Xinsys** (`Xinsys#6772`) and **NotPecunia** (`9soqko#7988`).

採用 **GPL-3.0-or-later** 授權，詳見 [LICENSE](LICENSE)。

