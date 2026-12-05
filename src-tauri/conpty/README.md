# 随 CC-Box 分发的 ConPTY（仅 Windows）

Windows 上 CC-Box 经 ConPTY 启动 Claude CLI。系统自带的 ConPTY（conhost.exe）随 Windows 版本而定，
Windows 10 上的旧版不转发鼠标上报模式和备用屏幕切换，还重编码粗体 / 反色。这里放微软单独发布的
新版，安装时与 `cc-box.exe` 放在同一目录，`portable-pty` 启动时优先加载它（`psuedocon.rs` 的
`load_conpty`：先找程序目录下的 `conpty.dll`，没有才用 `kernel32.dll` 里的系统版本）。

| 文件 | 来源 |
|---|---|
| `conpty.dll` | NuGet 包 `runtimes/win-x64/native/conpty.dll` |
| `OpenConsole.exe` | NuGet 包 `build/native/runtimes/x64/OpenConsole.exe`（`conpty.dll` 先在自身所在目录找它） |
| `LICENSE` | https://github.com/microsoft/terminal 的 LICENSE（MIT，© Microsoft Corporation） |

- 包：`Microsoft.Windows.Console.ConPTY`，当前版本 **1.24.260710001**（只认稳定版，不用 preview）
- 下载：`https://www.nuget.org/api/v2/package/Microsoft.Windows.Console.ConPTY/<版本>`（nupkg 即 zip）
- 两个文件都有微软的 Authenticode 签名，更新时用 `Get-AuthenticodeSignature` 复核

SHA256（1.24.260710001）：

```
39fba2713e2495117b1591ae8c32a3b904bea7aa66069cf7815e2844c76d75d8  conpty.dll
b7fd936c2668b87b9ecf7b3366dc6568afc1c6f981874cba3e955a1c35cf8160  OpenConsole.exe
```

打包：`tauri.windows.conf.json` 的 `bundle.resources` 把两个文件装到安装目录的 `conpty\`，`installer.nsh` 的
`NSIS_HOOK_POSTINSTALL` 再复制到 `cc-box.exe` 同目录（钩子里取不到项目目录，只能经资源机制带进来），卸载时删除。
