# Larp-jason

[English](README.md) | **繁體中文**

[![Latest Release](https://img.shields.io/github/v/release/JIMMY09272004/Larp-jason)](https://github.com/JIMMY09272004/Larp-jason/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/JIMMY09272004/Larp-jason/total)](https://github.com/JIMMY09272004/Larp-jason/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

**Larp-jason** 是以 [LarpCity](https://github.com/larpcity/larp) 為基礎的非官方 Windows 社群分支，專注於 AMD FSR 與 NVIDIA DLSS 畫格生成配速、相容性及操作體驗。v1.1 基於 LarpCity `v1.3.1-amd` 正式版，整合 AMD FidelityFX Swapchain 及改編自 [VODKA](https://github.com/skuza-oss/vodka) 的 Streamline 配速流程，並感謝 [larp-amd](https://github.com/iceboerg00/larp-amd) 社群在 AMD 畫格生成及配速研究上的貢獻。

本專案不包含遊戲本體、遊戲程式碼或素材；使用者須自行提供合法取得的遊戲檔案。本專案未獲遊戲開發商、LarpCity、AMD 或 NVIDIA 官方背書。

## 最新版本：v1.1

[完整發行說明](https://github.com/JIMMY09272004/Larp-jason/releases/tag/v1.1) · [歷史版本](https://github.com/JIMMY09272004/Larp-jason/releases)

| 下載 | 適用情境 |
|---|---|
| [FULL 完整版](https://github.com/JIMMY09272004/Larp-jason/releases/download/v1.1/Larp-jason-v1.1-windows-amd-FULL.zip) | 首次安裝；約 139.5 MB，包含執行環境 |
| [UPDATE 更新包](https://github.com/JIMMY09272004/Larp-jason/releases/download/v1.1/Larp-jason-v1.1-windows-amd-UPDATE.zip) | 既有 v1.0 或 LarpCity v1.3.1-amd；約 12.6 MB |
| [SHA256SUMS.txt](https://github.com/JIMMY09272004/Larp-jason/releases/download/v1.1/SHA256SUMS.txt) | 檔案完整性驗證 |
| [原始碼 Patch](https://github.com/JIMMY09272004/Larp-jason/releases/download/v1.1/Larp-jason-v1.1.patch) | 本次修改差異 |

## v1.1 功能與修正

| 功能 | 說明 |
|---|---|
| 上游基底 | LarpCity v1.3.1-amd 正式版（v1.0 為 rc.4） |
| AMD FSR 配速 | LARP（內建）／AMD 交換鏈 4.0.0 |
| FSR 元件 | FidelityFX SDK 2.4；FG 4.0.2（最高 2x）；超解析度標頭 4.1.1，支援的驅動執行期最高 4.1.2 |
| NVIDIA DLSS 配速 | LARP（預設）／VODKA 0.6.3（Streamline SDK 2.14.16）；多幀生成倍率依顯示卡及驅動支援而定，本版本未全面驗證 |
| 即時狀態 | F10 顯示實際配速器、版本、倍率及回退原因；250 ms 自動更新，支援 11 種語言 |
| 模式切換 | 回到 FSR 超解析度 + FSR 幀生成 + SDR 時自動重新掛載 AMD 交換鏈 |
| 穩定性修正 | 清理舊 DXGI 參考、避免 FidelityFX FG Context 重疊及誤設永久失敗旗標 |
| 啟動器 | 預設無邊框全螢幕，支援 30／40／60／160 FPS 目標 |
| 控制器 | 延續上游 DualSense HID、震動、自適應扳機、按鍵提示及鍵鼠支援 |

配速器控制生成畫格呈現的時序與間隔；選擇 AMD 交換鏈或 VODKA 並不保證增加原生 FPS，實際流暢度與相容性取決於硬體、驅動及設定。

## 安裝教學

### 首次安裝（FULL）

1. 解壓 FULL 套件，保留 `Larp/` 資料夾結構。
2. 執行 `configure.cmd`，指定自己合法取得且已解壓的遊戲資料夾。
3. 執行 `series-x.cmd`（建議 16 GB 以上 VRAM）或 `series-s.cmd`（可先用於 8–12 GB VRAM）。
4. 等待著色器／管線編譯完成，再進入遊戲並按 F10 設定畫面與幀生成。

### 既有安裝更新（UPDATE）

1. 關閉遊戲並備份原本的 Larp 資料夾。
2. 將 UPDATE 解壓至既有 `Larp` 的上一層目錄並覆蓋，避免變成 `Larp/Larp`。若自行更名安裝資料夾，請將更新包內 `Larp/` 的內容覆蓋至實際安裝目錄。
3. **更新包包含 options.ini 與 launch.ps1，會覆蓋這兩個檔案。** 請先備份並在更新後重新套用個人設定；舊版本的任意幀率設定不一定相容。
4. 更新包不包含 `data/`、`cache/`、`logs/`、`game-dir.txt`、`controls.ini`、`user.env` 或 `user.ps1`，正常覆蓋不會替換這些檔案。

著色器快取：依發行建置紀錄，從 v1.0 或 LarpCity v1.3.1-amd 升級不需重建；從 v1.3.0 或更早版本升級預期需要首次完整重建。實際仍受驅動與既有快取相容性影響。

## F10 配速器設定

經典選單：F10 → 畫面 → 幀生成器下方。新版選單：F10 → 影格 → 幀生成區塊。

| 建議起始設定 | AMD Radeon | NVIDIA RTX |
|---|---|---|
| 超解析度 | FSR | DLSS |
| 幀生成器 | FSR | DLSS |
| 幀生成倍率 | 2x（最高 2x） | 先用 2x，較高倍率須視硬體支援 |
| 配速器 | AMD 交換鏈 | VODKA（Streamline） |
| 渲染比例 | Quality（畫質） | Quality（畫質） |
| 輸出 | SDR | 依硬體及設定支援 |

- 經典選單按 Enter／手把 A 進入選擇，方向鍵切換，再按 Enter／A 確認；Esc／B 取消。
- 變更配速器選項後須重新啟動遊戲。F10 會顯示目前實際運作的配速器及版本。
- AMD 交換鏈僅支援 SDR；HDR 會回退至 LARP，切回 FSR + FSR + SDR 後會自動重新掛載。
- 混搭不同品牌超解析度與幀生成器或關閉超解析度時，配速器會鎖定於啟動器預設，原選擇仍保留。
- 遇到不穩定可改回 LARP 配速並重啟。詳細說明見安裝包的 `配速器說明.md`。

## 幀率、控制器及進階設定

```ini
; options.ini
frame_rate = 160
stream_budget = default
fsr_fg_version = default
```

`frame_rate` 支援 30、40、60、160；160 為實驗性目標，不保證實際 FPS，若出現遊戲速度、時序或穩定性問題，先改回 60（或 30／40）。`fsr_fg_version = default` 使用驅動提供的版本；若需排查可嘗試 3.1。實際載入版本以 F10 及日誌為準。

預設啟用無邊框、DualSense 自適應扳機及扳機震動，按鍵提示預設自動。個人環境變數可放在 `user.env`（例如 `LARP_PROMPTS=playstation`），亦可使用 `user.ps1`；參考 FULL 內的範例檔案。修改後重啟。

## 疑難排解與驗證

- 啟動失敗：確認完整解壓、遊戲路徑正確、顯示卡驅動及 [Visual C++ x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe) 已安裝。
- 生成畫格不順：先確認 F10 實際配速器、倍率、HDR 狀態；嘗試 LARP 配速或降低幀率。
- 控制器無反應：等待管線編譯完成，關閉可能攔截輸入的 Steam Input／DS4Windows 後再測試。
- 回報問題：[Issues](https://github.com/JIMMY09272004/Larp-jason/issues)；附上版本、顯示卡與驅動、CPU、RAM、設定及已去除個資的日誌（`logs/play.log` 或 `bin/larp.exe zip-logs` 產生的壓縮檔）。

校驗下載檔案（PowerShell）：`Get-FileHash .\Larp-jason-v1.1-windows-amd-FULL.zip -Algorithm SHA256`，與 SHA256SUMS.txt 比對。發行包已提供校驗資訊；v1.1 跨顯示卡實際遊戲與效能測試尚未全面驗證，舊版效能紀錄不應視為新版實測結果。

## 上游文件及原始碼

- [上游完整文件與安裝、控制器、故障排除、環境變數](https://github.com/larpcity/larp/tree/release/amd-v1.3.1/docs)
- [此儲存庫原有上游 README](https://github.com/JIMMY09272004/Larp-jason/blob/49ebe256a9d21bef44d7aff40e8501ec8a87b12d/README.md)
- v1.1 基底：`87f901788e88df0760a3dc486fed022a2755e2e5`；建置識別：`15f8847095a0c3f99c47440dfebbc3375a4dba8e`（見發行包 SOURCE.txt）。
- 目前公開 main 與 v1.1 標籤仍保留舊基底，完整對應原始碼 commit 尚待同步；請勿將 GitHub 自動產生的 Source code ZIP 誤認為 v1.1 建置原始碼。本次 Patch 可在發行頁下載，完整建置重現尚待驗證。

## 特別致謝

- **[LarpCity](https://github.com/larpcity/larp)**：本專案主要上游基礎，感謝維護者及所有貢獻者。
- **[larp-amd](https://github.com/iceboerg00/larp-amd)**：感謝 iceboerg00 與 AMD 社群在 Radeon 相容性、FSR 幀生成及配速研究上的工作與啟發。
- **[VODKA](https://github.com/skuza-oss/vodka)**：感謝 skuza-oss 及貢獻者；本專案 DLSS 配速流程改編自 VODKA v0.6.3（b419376，GPL-3.0）。
- **CNF、[VIctory](https://github.com/Marvisak/VIctory)、[Darner](https://github.com/tyr0nsur/Darner)、[XCL](https://github.com/ivall/xcl)**：原始基礎、相容性及行為參考。
- **[AMD FidelityFX](https://gpuopen.com/fidelityfx/)**、**[NVIDIA Streamline](https://github.com/NVIDIAGameWorks/Streamline)**：相關 SDK 與技術。

完整上游社群貢獻者名單保留於 [英文 README](README.md#credits-contributors--license) 與原有上游 README。感謝所有提供測試、除錯及修正的開發者。

## 授權

本專案原始碼依 GNU GPL-3.0-or-later 授權，見 [LICENSE](LICENSE)。VODKA 改編部分及第三方 SDK、DLL 依各自授權與聲明提供，詳見發行包授權文件、SOURCE.txt 與 BUILD.txt。保留上游及第三方著作權聲明。本專案為獨立社群分支。
