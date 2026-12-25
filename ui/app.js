(() => {
  const { invoke } = window.__TAURI__.core;
  const { open: openDialog } = window.__TAURI__.dialog;
  const { openUrl } = window.__TAURI__.opener;

  // Bilingual dictionary
  const I18N = {
    zh: {
      appTitle: "OpenCore 主题工坊",
      targetEfi: "目标 EFI",
      mountEfi: "挂载",
      unmountEfi: "卸载",
      pickEfiFolder: "选择目录…",
      filterAll: "全部主题",
      filterBuiltin: "内置主题",
      filterCustom: "自定义主题",
      btnWallpaperMaker: "✨ 图片制作壁纸主题",
      btnImportFolder: "+ 导入主题目录",
      btnBackups: "🕒 备份还原",
      selectThemeHint: "请从左侧选择一套主题以预览详情",
      themesCount: (n) => `共 ${n} 套主题`,
      badgeActive: "当前使用",
      badgeBuiltin: "内置主题",
      badgeCustom: "自定义主题",
      badgeLight: "浅色背景",
      badgeDark: "深色背景",
      metaAuthor: "作者",
      metaLicense: "开源协议",
      metaResolution: "适配分辨率",
      metaIcons: "图标资源",
      metaBg: "背景色",
      metaBgMode: "文字反色模式",
      iconsVal: (n) => `共 ${n} 枚 .icns`,
      lightDesc: "浅色背景（深色标签文字）",
      darkDesc: "深色背景（白色标签文字）",
      detailsHeading: "主题说明",
      openGithub: "在 GitHub 打开",
      removeCustom: "移除自定义主题",
      applyTheme: "应用此主题",
      reapplyTheme: "重新应用此主题",
      applying: "正在写入 EFI…",
      noEfiFound: "未检测到 EFI 分区（可点「选择目录…」指定本地 EFI）",
      mountedTag: "已挂载",
      unmountedTag: "未挂载",
      wpTitle: "✨ 图片一键制作 OpenCore 壁纸主题",
      wpDropTitle: "点击选择一张 PNG / JPG / WebP 壁纸",
      wpDropSub: "自动生成 1x + 2x HiDPI Background.icns 并检测浅/深色文字对比",
      wpChooseImg: "选择壁纸图片…",
      themeName: "主题名称（仅英文/数字/_/-）",
      wpResolution: "目标分辨率（生成 ic07 1x + ic13 2x）",
      wpCropMode: "画面裁剪模式",
      cropCover: "无拉伸居中裁切铺满（推荐 Cover）",
      cropContain: "完整显示并按边缘色补边（Contain）",
      wpIconPack: "配套图标样式",
      iconPackSherry: "搭配二次元清透图标集（橘雪莉 28 枚图标 · GPL-3.0）",
      iconPackNone: "仅生成 Background.icns（其余图标留空/沿用默认）",
      bgModeLabel: "背景色与启动项文字反色",
      bgAuto: "自动（按壁纸亮度智能判断）",
      bgLight: "浅色背景（深色标签文字）",
      bgDark: "深色背景（白色标签文字）",
      cancel: "取消",
      close: "关闭",
      gotIt: "知道了",
      wpCreateBtn: "生成并加入主题库",
      impTitle: "+ 导入现有 OpenCanopy 主题目录",
      impHowTo: "如何获取或准备 OpenCanopy 主题文件夹",
      impStep1T: "支持的主题目录结构",
      impStep1D: "准备包含 .icns 图标的文件夹（如 Background.icns、Selected.icns、Apple.icns、Windows.icns、HardDrive.icns、Cursor.icns 等）。导入时自动忽略并拒绝所有 .efi / .kext / .aml 文件。",
      impStep2T: "获取现成主题",
      impStep2D: "可直接从 GitHub 下载任意 OpenCanopy 主题包（如 Acidanthera/OcBinaryData、chris1111/My-Simple-OC-Theme 等），解压后选中包含 .icns 的目录。",
      impStep3T: "自动匹配浅/深色文字反色",
      impStep3D: "导入后会自动采样 Background.icns 亮度并计算 DefaultBackgroundColor（浅色壁纸自动配深色标签文字），也可手动覆盖。",
      impChooseDir: "选择主题文件夹…",
      impAddBtn: "添加到主题库",
      bakTitle: "🕒 config.plist 备份与一键还原",
      bakEmpty: "暂无备份记录。每次应用主题前都会自动备份 config.plist。",
      bakRestore: "还原到此备份",
      guideTitle: "OpenCore 开机主题使用教程",
      g1T: "100% 安全无损 · 不限任何黑苹果机型",
      g1D: "支持所有运行 OpenCore（OpenCanopy）的台式机与笔记本（macOS / Windows 双平台原生运行）。每次切换前都会自动备份 config.plist 并校验合法性，绝不修改任何 .efi 文件、SMBIOS 三码或 ACPI/Kext，不影响 UEFI Secure Boot。",
      g2T: "多 EFI 分区与 U 盘支持（macOS & Windows）",
      g2D: "自动探测本机硬盘与外接 U 盘的所有 GPT EFI 分区（ESP）。也可点击顶部「选择目录…」直接编辑电脑里的离线 EFI 文件夹；macOS 使用系统管理员授权，Windows 使用标准 UAC 提权挂载 ESP。",
      g3T: "自动配置浅/深色启动项标签文字",
      g3D: "本工具在切换主题时同步写入 Misc → Boot → PickerMode/PickerVariant/PickerAttributes 以及 NVRAM → Add/Delete → DefaultBackgroundColor，浅色壁纸自动触发 OpenCanopy 深色标签文字并消除黑屏闪烁。",
      g4T: "开源许可声明",
      g4D: "OpenCanopy Theme Studio 应用源码采用 MIT 协议；内置「橘雪莉（Tachibana Sherry）」主题作为独立资源包遵循 GNU GPL-3.0 协议（上游原作者 ylhcq，角色版权 © Acacia《魔法少女的魔女审判》）。",
      toastApplied: (name, n) => `已切换至「${name}」（复制 ${n} 枚 .icns 并已自动备份 config.plist），重启即可生效！`,
      toastMounted: (mp) => `EFI 已挂载至 ${mp}`,
      toastUnmounted: "已安全卸载 EFI 分区",
      toastRestored: "已成功还原所选 config.plist 备份！",
      toastCreated: (name) => `壁纸主题「${name}」已生成并加入主题库！`,
      toastImported: (name) => `自定义主题「${name}」已导入主题库！`,
      toastDeleted: (name) => `已从本地主题库移除「${name}」`,
      confirmDelete: (name) => `确定从本地主题库移除「${name}」吗？（不会删除已写入 EFI 分区的文件）`,
      confirmRestore: (ts) => `确定将当前目标 EFI 的 config.plist 还原为 ${ts} 的备份吗？（还原前会再存一份当前备份）`,
    },
    en: {
      appTitle: "OpenCanopy Theme Studio",
      targetEfi: "Target EFI",
      mountEfi: "Mount",
      unmountEfi: "Unmount",
      pickEfiFolder: "Pick Folder…",
      filterAll: "All",
      filterBuiltin: "Built-in",
      filterCustom: "Custom",
      btnWallpaperMaker: "✨ Wallpaper → Theme",
      btnImportFolder: "+ Import Folder",
      btnBackups: "🕒 Backups",
      selectThemeHint: "Select a theme on the left to inspect its preview and details.",
      themesCount: (n) => `${n} themes`,
      badgeActive: "Active",
      badgeBuiltin: "Built-in",
      badgeCustom: "Custom",
      badgeLight: "Light",
      badgeDark: "Dark",
      metaAuthor: "Author",
      metaLicense: "License",
      metaResolution: "Resolution",
      metaIcons: "Icon Assets",
      metaBg: "Background",
      metaBgMode: "Label Contrast",
      iconsVal: (n) => `${n} .icns files`,
      lightDesc: "Light background (dark labels)",
      darkDesc: "Dark background (light labels)",
      detailsHeading: "Details",
      openGithub: "Open on GitHub",
      removeCustom: "Remove Custom Theme",
      applyTheme: "Apply This Theme",
      reapplyTheme: "Re-apply This Theme",
      applying: "Applying to EFI…",
      noEfiFound: "No EFI partition detected (use Pick Folder… for a local EFI)",
      mountedTag: "Mounted",
      unmountedTag: "Unmounted",
      wpTitle: "✨ Create OpenCore Theme From Any Wallpaper",
      wpDropTitle: "Click to choose a PNG / JPG / WebP image",
      wpDropSub: "Generates 1x + 2x HiDPI Background.icns & auto-detects light/dark label contrast",
      wpChooseImg: "Choose Image…",
      themeName: "Theme Name (ASCII letters, digits, _ or -)",
      wpResolution: "Target Resolution (packs ic07 1x + ic13 2x)",
      wpCropMode: "Crop / Fit Mode",
      cropCover: "Zero-stretch Center Crop (Recommended Cover)",
      cropContain: "Fit Entire Image with Edge Fill (Contain)",
      wpIconPack: "Icon Pack",
      iconPackSherry: "Pair with Tachibana Sherry Icon Pack (28 icons · GPL-3.0)",
      iconPackNone: "Background.icns Only (use default icons)",
      bgModeLabel: "Background & Label Contrast",
      bgAuto: "Auto (sample wallpaper luminance)",
      bgLight: "Force Light Background (dark labels)",
      bgDark: "Force Dark Background (white labels)",
      cancel: "Cancel",
      close: "Close",
      gotIt: "Got it",
      wpCreateBtn: "Build & Add to Library",
      impTitle: "+ Import Existing OpenCanopy Theme Folder",
      impHowTo: "How to prepare an OpenCanopy theme folder",
      impStep1T: "Supported Folder Structure",
      impStep1D: "Pick a folder containing .icns files (Background.icns, Selected.icns, Apple.icns, Windows.icns, HardDrive.icns, Cursor.icns, etc.). Any .efi / .kext / .aml binaries are strictly ignored and rejected.",
      impStep2T: "Finding Ready-Made Themes",
      impStep2D: "Download any OpenCanopy theme pack from GitHub (e.g. Acidanthera/OcBinaryData or chris1111/My-Simple-OC-Theme), extract it, and choose the folder containing the .icns files.",
      impStep3T: "Automatic Light / Dark Label Contrast",
      impStep3D: "Automatically samples Background.icns luminance to compute DefaultBackgroundColor so OpenCanopy labels stay legible, with manual override anytime.",
      impChooseDir: "Choose Theme Folder…",
      impAddBtn: "Add to Library",
      bakTitle: "🕒 config.plist Backups & One-Click Restore",
      bakEmpty: "No backups yet. Every theme change automatically backs up config.plist first.",
      bakRestore: "Restore",
      guideTitle: "OpenCanopy Theme Studio Guide",
      g1T: "100% Safe · Universal Across Any Hackintosh",
      g1D: "Works natively on macOS and Windows for any OpenCore (OpenCanopy) desktop or laptop. Every change backs up and validates config.plist, and never touches .efi binaries, SMBIOS, ACPI, or Kexts.",
      g2T: "Multi-EFI Partition & USB Support",
      g2D: "Detects all internal and USB GPT EFI System Partitions, plus lets you pick any offline EFI folder directly.",
      g3T: "Automatic Light / Dark Label Contrast",
      g3D: "Updates Misc → Boot (PickerMode, PickerVariant, PickerAttributes) and NVRAM Add/Delete DefaultBackgroundColor so light themes automatically render crisp dark labels.",
      g4T: "Open-Source Licenses",
      g4D: "App source is MIT-licensed. The bundled Tachibana Sherry theme is distributed as an independent GPL-3.0 resource bundle (upstream author ylhcq; character © Acacia).",
      toastApplied: (name, n) => `Applied "${name}" (${n} .icns copied, config.plist backed up). Restart to enjoy!`,
      toastMounted: (mp) => `Mounted EFI at ${mp}`,
      toastUnmounted: "Unmounted EFI partition safely.",
      toastRestored: "Restored selected config.plist backup!",
      toastCreated: (name) => `Built wallpaper theme "${name}" and added to library!`,
      toastImported: (name) => `Imported custom theme "${name}"!`,
      toastDeleted: (name) => `Removed "${name}" from local library.`,
      confirmDelete: (name) => `Remove "${name}" from your local library? Files already installed on EFI are not deleted.`,
      confirmRestore: (ts) => `Restore config.plist on the selected EFI to backup ${ts}? (A fresh backup of current config.plist will be saved first.)`,
    },
  };

  const state = {
    lang: (navigator.language || "").toLowerCase().startsWith("zh") ? "zh" : "en",
    appInfo: null,
    efiTargets: [],
    customFolders: [],
    selectedEfiId: null,
    themes: [],
    category: "all",
    selectedThemeId: null,
    busy: false,
    wpImagePath: null,
    impFolderPath: null,
  };

  const $ = (id) => document.getElementById(id);
  const t = (key, ...args) => {
    const val = I18N[state.lang][key] ?? I18N.en[key] ?? key;
    return typeof val === "function" ? val(...args) : val;
  };

  function applyI18n() {
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key && I18N[state.lang][key]) {
        el.textContent = t(key);
      }
    });
    $("btnLang").textContent = state.lang === "zh" ? "EN" : "中文";
    renderEfiSelect();
    renderThemeList();
    renderDetail();
  }

  let toastTimer = null;
  function showToast(msg, kind = "") {
    const el = $("toast");
    el.textContent = msg;
    el.className = `toast ${kind}`;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.add("hidden"), 4200);
  }

  function currentEfi() {
    const all = [...state.efiTargets, ...state.customFolders];
    return all.find((e) => e.id === state.selectedEfiId) || all[0] || null;
  }

  async function refreshAll() {
    try {
      const detected = await invoke("list_efi_targets");
      state.efiTargets = detected;

      // Refresh custom folders silently
      const keptFolders = [];
      for (const cf of state.customFolders) {
        if (cf.mountPoint) {
          try {
            const refreshed = await invoke("inspect_efi_folder", { path: cf.mountPoint });
            keptFolders.push(refreshed);
          } catch (_) {}
        }
      }
      state.customFolders = keptFolders;

      const allEfis = [...state.efiTargets, ...state.customFolders];
      if (!allEfis.some((e) => e.id === state.selectedEfiId)) {
        const preferred = allEfis.find((e) => e.hasOpencore) || allEfis.find((e) => e.mountPoint) || allEfis[0];
        state.selectedEfiId = preferred ? preferred.id : null;
      }

      const activeEfi = currentEfi();
      const mountedRoot = activeEfi && activeEfi.mountPoint ? activeEfi.mountPoint : null;
      state.themes = await invoke("list_themes", { mountedEfiRoot: mountedRoot });

      if (!state.themes.some((th) => th.id === state.selectedThemeId)) {
        // Default select active theme or Tachibana Sherry
        const activeVar = activeEfi?.activeVariant?.toLowerCase();
        const match =
          state.themes.find((th) => activeVar && th.pickerVariant.toLowerCase() === activeVar) ||
          state.themes.find((th) => th.id === "builtin:TachibanaSherry") ||
          state.themes[0];
        state.selectedThemeId = match ? match.id : null;
      }

      renderEfiSelect();
      renderThemeList();
      renderDetail();
    } catch (err) {
      showToast(String(err), "error");
    }
  }

  function renderEfiSelect() {
    const sel = $("efiSelect");
    const all = [...state.efiTargets, ...state.customFolders];
    sel.innerHTML = "";
    if (all.length === 0) {
      const opt = document.createElement("option");
      opt.value = "";
      opt.textContent = t("noEfiFound");
      sel.appendChild(opt);
      $("btnMountToggle").disabled = true;
      return;
    }

    for (const e of all) {
      const opt = document.createElement("option");
      opt.value = e.id;
      const mountLabel = e.mountPoint ? `${t("mountedTag")}: ${e.mountPoint}` : t("unmountedTag");
      const ocTag = e.hasOpencore ? " · OpenCore" : "";
      opt.textContent = `${e.device} (${e.volumeName}, ${e.sizeDisplay}) — ${mountLabel}${ocTag}`;
      if (e.id === state.selectedEfiId) opt.selected = true;
      sel.appendChild(opt);
    }

    const cur = currentEfi();
    const mountBtn = $("btnMountToggle");
    if (!cur || cur.isCustomFolder) {
      mountBtn.disabled = true;
      mountBtn.textContent = t("mountEfi");
    } else {
      mountBtn.disabled = state.busy;
      mountBtn.textContent = cur.mountPoint ? t("unmountEfi") : t("mountEfi");
    }
  }

  function filteredThemes() {
    if (state.category === "all") return state.themes;
    return state.themes.filter((th) => th.category === state.category);
  }

  function isThemeActive(th) {
    const cur = currentEfi();
    if (!cur || !cur.activeVariant) return false;
    return cur.activeVariant.toLowerCase() === th.pickerVariant.toLowerCase();
  }

  function renderThemeList() {
    const list = $("themeList");
    const items = filteredThemes();
    $("themeCount").textContent = t("themesCount", items.length);
    list.innerHTML = "";

    for (const th of items) {
      const row = document.createElement("div");
      row.className = "theme-card-row" + (th.id === state.selectedThemeId ? " selected" : "");
      row.onclick = () => {
        state.selectedThemeId = th.id;
        renderThemeList();
        renderDetail();
      };

      const thumb = document.createElement("div");
      thumb.className = "row-thumb";
      if (th.thumbDataUrl || th.previewDataUrl) {
        const img = document.createElement("img");
        img.src = th.thumbDataUrl || th.previewDataUrl;
        thumb.appendChild(img);
      }

      const info = document.createElement("div");
      info.className = "row-info";

      const top = document.createElement("div");
      top.className = "row-top";

      const title = document.createElement("span");
      title.className = "row-title";
      title.textContent = th.title;

      const pill = document.createElement("span");
      if (isThemeActive(th)) {
        pill.className = "pill pill-green";
        pill.textContent = t("badgeActive");
      } else if (th.category === "builtin") {
        pill.className = "pill pill-blue";
        pill.textContent = t("badgeBuiltin");
      } else {
        pill.className = "pill pill-purple";
        pill.textContent = t("badgeCustom");
      }

      top.appendChild(title);
      top.appendChild(pill);

      const sub = document.createElement("div");
      sub.className = "row-sub";
      sub.textContent = th.pickerVariant;

      info.appendChild(top);
      info.appendChild(sub);
      row.appendChild(thumb);
      row.appendChild(info);
      list.appendChild(row);
    }
  }

  function renderDetail() {
    const pane = $("detailPane");
    const items = filteredThemes();
    const th = items.find((x) => x.id === state.selectedThemeId) || items[0];
    if (!th) {
      pane.innerHTML = `<div class="empty-state">${t("selectThemeHint")}</div>`;
      return;
    }
    state.selectedThemeId = th.id;
    const active = isThemeActive(th);

    const pills = [];
    if (active) pills.push(`<span class="pill pill-green">${t("badgeActive")}</span>`);
    pills.push(
      th.category === "builtin"
        ? `<span class="pill pill-blue">${t("badgeBuiltin")}</span>`
        : `<span class="pill pill-purple">${t("badgeCustom")}</span>`
    );
    pills.push(
      th.isLightBackground
        ? `<span class="pill pill-orange">${t("badgeLight")}</span>`
        : `<span class="pill pill-indigo">${t("badgeDark")}</span>`
    );
    if (th.hasExplicitLicense) {
      pills.push(`<span class="pill pill-muted">${escapeHtml(th.license)}</span>`);
    }

    const previewHtml = th.previewDataUrl
      ? `<img src="${th.previewDataUrl}" alt="${escapeHtml(th.title)}" />`
      : `<div class="hero-placeholder"><span>🖼️</span><span>No Background.icns preview</span></div>`;

    const bgDesc = `${th.backgroundHex || (th.isLightBackground ? "#EEF4FB" : "#000000")} · ${
      th.isLightBackground ? t("lightDesc") : t("darkDesc")
    }`;

    const bgSelectorHtml = th.inLocalLibrary
      ? `
        <div class="meta-divider"></div>
        <div class="meta-row">
          <div class="meta-key">${t("metaBgMode")}</div>
          <div class="meta-val">
            <select id="detailBgMode" class="select-input">
              <option value="auto" ${th.backgroundMode === "auto" ? "selected" : ""}>${t("bgAuto")}</option>
              <option value="light" ${th.backgroundMode === "light" ? "selected" : ""}>${t("bgLight")}</option>
              <option value="dark" ${th.backgroundMode === "dark" ? "selected" : ""}>${t("bgDark")}</option>
            </select>
          </div>
        </div>`
      : "";

    const highlightsHtml = th.highlights
      .map((line) => `<li>${escapeHtml(line)}</li>`)
      .join("");

    const leftFooterBtn = th.homepage
      ? `<button id="btnOpenHomepage" class="btn btn-secondary">${t("openGithub")}</button>`
      : th.inLocalLibrary
      ? `<button id="btnRemoveTheme" class="btn btn-danger-soft">${t("removeCustom")}</button>`
      : "";

    const cur = currentEfi();
    const applyLabel = state.busy
      ? t("applying")
      : active
      ? t("reapplyTheme")
      : t("applyTheme");

    pane.innerHTML = `
      <div class="detail-header">
        <div class="detail-title-row">
          <h1 class="detail-title">${escapeHtml(th.title)}</h1>
          ${pills.join("")}
        </div>
        <div class="detail-variant">${escapeHtml(th.pickerVariant)}</div>
      </div>

      <div class="detail-scroll">
        <div class="hero-preview">${previewHtml}</div>

        <div class="meta-card">
          <div class="meta-row"><div class="meta-key">${t("metaAuthor")}</div><div class="meta-val">${escapeHtml(th.author)}</div></div>
          <div class="meta-row"><div class="meta-key">${t("metaLicense")}</div><div class="meta-val">${escapeHtml(th.license)}</div></div>
          <div class="meta-row"><div class="meta-key">${t("metaResolution")}</div><div class="meta-val">${escapeHtml(th.resolution)}</div></div>
          <div class="meta-row"><div class="meta-key">${t("metaIcons")}</div><div class="meta-val">${t("iconsVal", th.icnsCount)}</div></div>
          <div class="meta-row"><div class="meta-key">${t("metaBg")}</div><div class="meta-val">${escapeHtml(bgDesc)}</div></div>
          ${bgSelectorHtml}
        </div>

        <div class="details-section">
          <h3>${t("detailsHeading")}</h3>
          <ul>${highlightsHtml}</ul>
        </div>
      </div>

      <div class="detail-footer">
        ${leftFooterBtn}
        <div class="spacer"></div>
        <button id="btnApplyTheme" class="btn btn-primary" ${state.busy || !cur ? "disabled" : ""}>${applyLabel}</button>
      </div>
    `;

    const bgSel = $("detailBgMode");
    if (bgSel) {
      bgSel.onchange = async () => {
        try {
          await invoke("update_theme_bg_mode", { name: th.title, backgroundMode: bgSel.value });
          await refreshAll();
        } catch (err) {
          showToast(String(err), "error");
        }
      };
    }

    const hpBtn = $("btnOpenHomepage");
    if (hpBtn && th.homepage) {
      hpBtn.onclick = () => openUrl(th.homepage);
    }

    const rmBtn = $("btnRemoveTheme");
    if (rmBtn) {
      rmBtn.onclick = async () => {
        if (!window.confirm(t("confirmDelete", th.title))) return;
        try {
          await invoke("delete_custom_theme", { name: th.title });
          showToast(t("toastDeleted", th.title), "success");
          await refreshAll();
        } catch (err) {
          showToast(String(err), "error");
        }
      };
    }

    const applyBtn = $("btnApplyTheme");
    if (applyBtn) {
      applyBtn.onclick = async () => {
        const target = currentEfi();
        if (!target || state.busy) return;
        state.busy = true;
        renderDetail();
        renderEfiSelect();
        try {
          const res = await invoke("apply_theme", { target, theme: th });
          showToast(t("toastApplied", th.title, res.copiedIcns), "success");
          await refreshAll();
        } catch (err) {
          showToast(String(err), "error");
        } finally {
          state.busy = false;
          renderDetail();
          renderEfiSelect();
        }
      };
    }
  }

  function escapeHtml(s) {
    return String(s ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  // Modal helpers
  function openModal(id) { $(id).classList.remove("hidden"); }
  function closeModal(id) { $(id).classList.add("hidden"); }
  document.querySelectorAll("[data-close]").forEach((btn) => {
    btn.onclick = () => closeModal(btn.getAttribute("data-close"));
  });

  // Event bindings
  $("efiSelect").onchange = async (e) => {
    state.selectedEfiId = e.target.value;
    await refreshAll();
  };

  $("btnMountToggle").onclick = async () => {
    const cur = currentEfi();
    if (!cur || cur.isCustomFolder || state.busy) return;
    state.busy = true;
    renderEfiSelect();
    try {
      if (cur.mountPoint) {
        await invoke("unmount_efi_partition", { device: cur.device });
        showToast(t("toastUnmounted"), "success");
      } else {
        const mp = await invoke("mount_efi_partition", { device: cur.device });
        showToast(t("toastMounted", mp), "success");
      }
      await refreshAll();
    } catch (err) {
      showToast(String(err), "error");
    } finally {
      state.busy = false;
      renderEfiSelect();
    }
  };

  $("btnPickEfiFolder").onclick = async () => {
    const dir = await openDialog({ directory: true, multiple: false });
    if (!dir) return;
    try {
      const target = await invoke("inspect_efi_folder", { path: dir });
      state.customFolders = state.customFolders.filter((x) => x.id !== target.id);
      state.customFolders.push(target);
      state.selectedEfiId = target.id;
      await refreshAll();
    } catch (err) {
      showToast(String(err), "error");
    }
  };

  $("btnRefresh").onclick = () => refreshAll();

  $("categoryFilter").querySelectorAll(".seg-btn").forEach((btn) => {
    btn.onclick = () => {
      $("categoryFilter").querySelectorAll(".seg-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      state.category = btn.getAttribute("data-cat");
      renderThemeList();
      renderDetail();
    };
  });

  $("btnLang").onclick = () => {
    state.lang = state.lang === "zh" ? "en" : "zh";
    applyI18n();
  };

  $("btnGuide").onclick = () => openModal("modalGuide");

  // Wallpaper Maker flow
  async function pickWallpaperImage() {
    const file = await openDialog({
      multiple: false,
      filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
    if (!file) return;
    $("wpError").classList.add("hidden");
    try {
      const info = await invoke("inspect_wallpaper_image", { path: file });
      state.wpImagePath = info.path;
      $("wpPreviewImg").src = info.previewDataUrl;
      $("wpPreviewWrap").classList.remove("hidden");
      $("wpDropPrompt").classList.add("hidden");
      $("wpImageMeta").textContent = `${info.tone.width}×${info.tone.height} · ${info.tone.hexRgb} (${
        info.tone.isLight ? t("badgeLight") : t("badgeDark")
      })`;
      $("wpImageMeta").classList.remove("hidden");
      if (!$("wpName").value.trim()) $("wpName").value = info.suggestedName;
      $("btnCreateWallpaper").disabled = false;
    } catch (err) {
      $("wpError").textContent = String(err);
      $("wpError").classList.remove("hidden");
    }
  }

  $("btnWallpaperMaker").onclick = () => {
    $("wpError").classList.add("hidden");
    openModal("modalWallpaper");
  };
  $("wpDropZone").onclick = pickWallpaperImage;
  $("btnPickWallpaper").onclick = pickWallpaperImage;

  $("btnCreateWallpaper").onclick = async () => {
    if (!state.wpImagePath) return;
    const name = $("wpName").value.trim();
    const [tw, th] = $("wpResolution").value.split("x").map(Number);
    $("btnCreateWallpaper").disabled = true;
    $("wpError").classList.add("hidden");
    try {
      const created = await invoke("create_wallpaper_theme", {
        sourceImage: state.wpImagePath,
        name,
        targetWidth: tw,
        targetHeight: th,
        cropMode: $("wpCropMode").value,
        baseIconPack: $("wpIconPack").value,
        backgroundMode: $("wpBgMode").value,
      });
      closeModal("modalWallpaper");
      state.category = "all";
      state.selectedThemeId = created.id;
      showToast(t("toastCreated", created.title), "success");
      await refreshAll();
    } catch (err) {
      $("wpError").textContent = String(err);
      $("wpError").classList.remove("hidden");
    } finally {
      $("btnCreateWallpaper").disabled = false;
    }
  };

  // Import Theme Folder flow
  $("btnImportFolder").onclick = () => {
    $("impError").classList.add("hidden");
    openModal("modalImport");
  };

  $("btnPickImportDir").onclick = async () => {
    const dir = await openDialog({ directory: true, multiple: false });
    if (!dir) return;
    $("impError").classList.add("hidden");
    try {
      const insp = await invoke("inspect_theme_folder", { path: dir });
      state.impFolderPath = insp.folderPath;
      $("impDirPath").textContent = insp.folderPath;
      $("impName").value = insp.suggestedName;
      if (insp.previewDataUrl) {
        $("impPreviewImg").src = insp.previewDataUrl;
      }
      const skipped = insp.skippedEfiCount > 0 ? ` · Skipped ${insp.skippedEfiCount} .efi` : "";
      const toneStr = insp.tone ? ` · ${insp.tone.width}×${insp.tone.height} ${insp.tone.hexRgb}` : "";
      $("impStats").textContent = `${insp.icnsCount} .icns${toneStr}${skipped}`;
      $("impInspectBox").classList.remove("hidden");
      $("btnConfirmImport").disabled = false;
    } catch (err) {
      $("impInspectBox").classList.add("hidden");
      $("btnConfirmImport").disabled = true;
      $("impError").textContent = String(err);
      $("impError").classList.remove("hidden");
    }
  };

  $("btnConfirmImport").onclick = async () => {
    if (!state.impFolderPath) return;
    $("btnConfirmImport").disabled = true;
    $("impError").classList.add("hidden");
    try {
      const imported = await invoke("import_theme_folder", {
        path: state.impFolderPath,
        name: $("impName").value.trim(),
        backgroundMode: $("impBgMode").value,
      });
      closeModal("modalImport");
      state.category = "all";
      state.selectedThemeId = imported.id;
      showToast(t("toastImported", imported.title), "success");
      await refreshAll();
    } catch (err) {
      $("impError").textContent = String(err);
      $("impError").classList.remove("hidden");
    } finally {
      $("btnConfirmImport").disabled = false;
    }
  };

  // Backups & Restore flow
  $("btnBackups").onclick = async () => {
    const list = await invoke("list_backups");
    $("bakDirHint").textContent = state.appInfo ? state.appInfo.backupsDir : "";
    const box = $("backupList");
    box.innerHTML = "";
    if (!list.length) {
      box.innerHTML = `<div class="muted-note">${t("bakEmpty")}</div>`;
    } else {
      for (const b of list) {
        const row = document.createElement("div");
        row.className = "backup-row";
        row.innerHTML = `
          <div class="backup-info">
            <div class="backup-title">${escapeHtml(b.createdAt)} · ${escapeHtml(b.label)}</div>
            <div class="backup-sub">${escapeHtml(b.pickerVariant)} (${(b.sizeBytes / 1024).toFixed(1)} KB)</div>
          </div>
          <button class="btn btn-secondary">${t("bakRestore")}</button>
        `;
        row.querySelector("button").onclick = async () => {
          const target = currentEfi();
          if (!target) {
            showToast(t("noEfiFound"), "error");
            return;
          }
          if (!window.confirm(t("confirmRestore", b.createdAt))) return;
          try {
            await invoke("restore_backup", { target, backupPlistPath: b.plistPath });
            showToast(t("toastRestored"), "success");
            closeModal("modalBackups");
            await refreshAll();
          } catch (err) {
            showToast(String(err), "error");
          }
        };
        box.appendChild(row);
      }
    }
    openModal("modalBackups");
  };

  // Auto-refresh EFI mount status when window regains focus (e.g. after ejecting in Finder/Explorer!)
  window.addEventListener("focus", () => {
    if (!state.busy) refreshAll();
  });

  // Boot
  (async () => {
    try {
      state.appInfo = await invoke("get_app_info");
      $("platformBadge").textContent = `v${state.appInfo.version} · ${state.appInfo.os}`;
    } catch (_) {}
    applyI18n();
    await refreshAll();
  })();
})();
