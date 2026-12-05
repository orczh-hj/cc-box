; CC-Box NSIS Installer Hooks
; Windows 资源管理器右键菜单注册；随包分发的新版 ConPTY（见 conpty/README.md）

!macro NSIS_HOOK_POSTINSTALL
  ; 新版 ConPTY 与 cc-box.exe 同目录：portable-pty 优先加载程序目录下的 conpty.dll。
  ; 文件由 tauri.windows.conf.json 的 resources 先装到 $INSTDIR\conpty（钩子里拿不到
  ; 项目目录的绝对路径，只能经 Tauri 的资源机制带进来；资源映射的目标是相对 $INSTDIR
  ; 的，不是 resources\ 下），这里再复制到程序目录。CopyFiles 失败不报错，改路径后要看
  ; 生成的 installer.nsi 里 "Copy resources" 一段的实际路径
  CopyFiles /SILENT "$INSTDIR\conpty\conpty.dll" "$INSTDIR"
  CopyFiles /SILENT "$INSTDIR\conpty\OpenConsole.exe" "$INSTDIR"

  ; 右键文件夹："使用 CC-Box 打开"
  WriteRegStr HKCU "Software\Classes\Directory\shell\cc-box" "" "使用 CC-Box 打开"
  WriteRegStr HKCU "Software\Classes\Directory\shell\cc-box" "Icon" "$INSTDIR\cc-box.exe"
  WriteRegStr HKCU "Software\Classes\Directory\shell\cc-box\command" "" '"$INSTDIR\cc-box.exe" "%1"'

  ; 右键空白处："在此处打开 CC-Box"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\cc-box" "" "在此处打开 CC-Box"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\cc-box" "Icon" "$INSTDIR\cc-box.exe"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\cc-box\command" "" '"$INSTDIR\cc-box.exe" "%V"'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; 随包分发的新版 ConPTY
  Delete /REBOOTOK "$INSTDIR\conpty.dll"
  Delete /REBOOTOK "$INSTDIR\OpenConsole.exe"

  ; 移除右键菜单注册表项
  DeleteRegKey HKCU "Software\Classes\Directory\shell\cc-box"
  DeleteRegKey HKCU "Software\Classes\Directory\Background\shell\cc-box"
!macroend
