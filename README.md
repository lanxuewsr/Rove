# Rove

本项目在 [RustDesk](https://github.com/rustdesk/rustdesk) 基础上修改，仅供个人自用，非官方版本。仅连接本人拥有或已获授权的设备。保留上游版权声明与 [AGPL 许可](LICENCE)。

## 使用

在两端的设置中打开「网络 → ID/中继服务器」，填写自建 ID 地址和对应的公钥。未设置或清空 ID 后，客户端停止注册并拒绝远控。请勿将密钥或自建服务器信息提交到仓库。

- ID 使用默认端口 21116。中继留空时使用同一主机的 ID 端口加一。
- 分开部署时，请在两端填写各自可访问的中继地址，省略端口时使用 21117。
- 客户端忽略服务器返回的中继地址。无法连接时检查本地配置和服务器状态，不回退到公共服务。

## 构建

手动运行 Actions 中的 Build Rove，下载 Windows x64 和 Android arm64 构件。Windows 版未经代码签名，Android 版使用构建机临时调试签名。再次构建的 APK 可能无法覆盖安装。

上游客户端基线为 `0ecb288fd10273fc3e5d789ad8cfe6af181aec13`。为使自建服务器策略随仓库一起构建，`libs/hbb_common` 取自 [上游对应版本](https://github.com/rustdesk/hbb_common/tree/4aa4ed26519b15ede45ca3fa5b955c687b4cd3ae)，在本仓库内维护。
