# Minimal EVM Wallet — 技术规格书
## Rust + egui/eframe + Alloy
**文档状态：Implementation Specification / Codex Execution Plan**  
**版本：v1.0**  
**基准日期：2026-08-28**

> 本文档用于直接交给 Codex 实施。目标不是制作 MetaMask/Rabby 的替代品，而是实现一个小型、可审计、桌面原生、工具型的 EVM 钱包。

---

# 1. 项目目标

实现一个桌面端 Minimal EVM Wallet，核心能力只有：

1. 导入一个 EVM 私钥。
2. 将私钥保存为标准加密 keystore，而不是明文保存。
3. 启动后处于 Locked 状态，输入密码后 Unlock。
4. 显示当前账户地址。
5. 支持多个 EVM Network 切换。
6. 查询原生币余额。
7. 查询用户手动添加的 ERC-20 Token 余额。
8. 发起原生币转账。
9. 发起 ERC-20 `transfer()`。
10. 查询交易历史。
11. 点击交易后在系统浏览器打开对应区块链 Explorer。
12. 提供明确的交易确认页，签名前展示交易意图。
13. 所有签名均在本机完成，RPC/Explorer 永远不得接触私钥。

第一阶段默认支持：

- Ethereum Mainnet — Chain ID `1`
- BNB Smart Chain Mainnet — Chain ID `56`

开发/测试环境支持：

- Ethereum Sepolia — Chain ID `11155111`
- BNB Smart Chain Testnet — Chain ID `97`
- Local Anvil — Chain ID 由测试实例决定

---

# 2. 明确不做的功能

V1 不实现以下功能：

- Seed Phrase / BIP-39
- HD Wallet / 多账户派生
- 多私钥账户管理
- BTC / Solana / 非 EVM 链
- Bridge / 跨链转账
- Swap
- DEX
- WalletConnect
- dApp Browser
- 浏览器插件
- NFT 管理
- Staking
- DeFi
- Account Abstraction / ERC-4337
- Cloud Sync
- 私钥云备份
- 自动 Token Discovery
- 资产价格行情
- 法币估值
- 内置完整区块浏览器
- 内置 WebView

“多链”仅表示：

> 同一个 EVM 地址在不同 EVM Network 上切换 RPC、Chain ID、原生币、Token 列表和 Explorer。

它不表示资产可以直接从 Ethereum 转到 BNB Smart Chain。

---

# 3. 技术栈

## 3.1 核心技术

- Language: Rust
- GUI: `egui`
- Application framework: `eframe`
- EVM stack: `alloy`
- Async runtime: `tokio`
- Serialization: `serde`, `serde_json`, `toml`
- HTTP: Alloy Provider + `reqwest`
- Error model: `thiserror`
- Sensitive-memory helper: `zeroize`
- Logging: `tracing`
- URL opening: `open` 或等价的轻量库
- App data directory: `directories` 或等价库

## 3.2 版本基线

截至 2026-08-28 的实现基线：

- `eframe = 0.36.1`
- `egui = 0.36.1`
- `alloy = 2.4.1`
- `zeroize = 1.9.0`
- `tokio = 1.x`

Codex 开始实现时：

1. 先按上述版本创建工程。
2. 只允许做 patch/minor 范围的兼容调整。
3. 若 API 已变化，优先参考当前官方文档。
4. 不允许为了“代码更短”自行替换成 ethers-rs、web3-rs 或 JavaScript SDK。
5. 不允许自行实现 secp256k1、RLP、EIP-2718 或 keystore 密码学。

---

# 4. 总体架构

系统必须分成三个层次：

```text
┌──────────────────────────────────────────────────┐
│                    egui / eframe                 │
│                                                  │
│  Overview   Send   Transactions   Settings       │
│                                                  │
│  UI State ONLY                                   │
└──────────────────────┬───────────────────────────┘
                       │ WalletCommand
                       ▼
┌──────────────────────────────────────────────────┐
│                  Wallet Worker                   │
│                                                  │
│ Dedicated worker thread + Tokio runtime          │
│                                                  │
│ WalletService                                    │
│ ├── UnlockedSession                              │
│ ├── ChainService                                 │
│ ├── TransferService                              │
│ ├── TokenService                                 │
│ └── HistoryService                               │
└──────────────┬─────────────────┬─────────────────┘
               │                 │
               ▼                 ▼
       Alloy RPC Provider    HistoryProvider
               │                 │
               ▼                 ▼
          EVM Network       Explorer / Indexer API
```

核心原则：

> `WalletApp`（egui UI 对象）不得持有 PrivateKeySigner、明文私钥、keystore 密码或任何可恢复私钥的对象。

签名对象只能存在于后台 `WalletWorker` / `UnlockedSession`。

---

# 5. UI 与 Wallet Core 的通信

使用消息传递，不让 UI 直接调用 signer。

建议：

```rust
enum WalletCommand {
    ImportPrivateKey { private_key: SecretString, password: SecretString },
    Unlock { password: SecretString },
    Lock,

    SetChain { chain_id: u64 },

    RefreshBalances,
    RefreshHistory,

    AddToken { chain_id: u64, contract: Address },
    RemoveToken { chain_id: u64, contract: Address },

    PrepareTransfer(TransferRequest),
    ConfirmTransfer { preparation_id: Uuid },

    OpenExplorerTx { tx_hash: B256 },
}
```

后台向 UI 返回：

```rust
enum WalletEvent {
    Locked,
    Unlocked(AccountSnapshot),

    ChainChanged(ChainSnapshot),

    BalancesUpdated(BalanceSnapshot),
    HistoryUpdated(Vec<HistoryItem>),

    TransferPrepared(TransferPreview),
    TransferBroadcast(BroadcastResult),
    TransferConfirmed(TransactionReceiptSummary),

    Error(AppErrorView),
}
```

`SecretString` 使用项目自己的轻量包装类型：

```rust
struct SecretString(Zeroizing<String>);
```

要求：

- 不实现 `Debug`，或 `Debug` 固定输出 `[REDACTED]`。
- 不实现 `Display`。
- Drop 时由 `Zeroizing` 清理底层 String buffer。
- 不 clone，除非完全无法避免。
- Command 从 UI 发送后，UI 中对应输入框立即清空。

---

# 6. 线程模型

egui 是即时模式 UI，`eframe::App::update()` 不得被网络请求阻塞。

禁止：

```rust
fn update(...) {
    runtime.block_on(provider.get_balance(...));
}
```

正确模型：

```text
egui UI thread
    │
    │ WalletCommand
    ▼
crossbeam/std/tokio channel
    │
    ▼
Wallet Worker Thread
    │
    ├── owns Tokio Runtime
    ├── owns signer
    └── does all async I/O
    │
    │ WalletEvent
    ▼
egui UI thread
```

UI 每帧：

1. `try_recv()` 消费所有 `WalletEvent`。
2. 更新 UI state。
3. 后台事件到达后调用/触发 `ctx.request_repaint()`。
4. RPC 失败不得阻塞界面。

---

# 7. 推荐工程目录

```text
minimal-evm-wallet/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── SECURITY.md
├── .gitignore
│
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── worker.rs
│   │
│   ├── core/
│   │   ├── mod.rs
│   │   ├── wallet.rs
│   │   ├── session.rs
│   │   ├── chain.rs
│   │   ├── balance.rs
│   │   ├── token.rs
│   │   ├── transfer.rs
│   │   └── history.rs
│   │
│   ├── infrastructure/
│   │   ├── mod.rs
│   │   ├── rpc.rs
│   │   ├── keystore.rs
│   │   ├── history_provider.rs
│   │   ├── etherscan.rs
│   │   ├── config.rs
│   │   └── filesystem.rs
│   │
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── theme.rs
│   │   ├── overview.rs
│   │   ├── send.rs
│   │   ├── transactions.rs
│   │   ├── settings.rs
│   │   ├── unlock.rs
│   │   └── components.rs
│   │
│   ├── model/
│   │   ├── mod.rs
│   │   ├── account.rs
│   │   ├── chain.rs
│   │   ├── asset.rs
│   │   ├── transaction.rs
│   │   └── error.rs
│   │
│   └── util/
│       ├── amount.rs
│       ├── secret.rs
│       └── redact.rs
│
├── config/
│   └── chains.example.toml
│
└── tests/
    ├── amount_tests.rs
    ├── chain_tests.rs
    ├── explorer_tests.rs
    ├── keystore_tests.rs
    └── anvil_integration.rs
```

如果实现过程中发现目录过度拆分，可以合并小文件，但必须继续保持：

- UI
- wallet core
- infrastructure
- sensitive session

四个边界。

---

# 8. Chain 模型

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChainConfig {
    pub chain_id: u64,
    pub name: String,
    pub short_name: String,

    pub native_currency: NativeCurrency,

    pub rpc_url: String,
    pub explorer_url: String,

    pub history: HistoryConfig,
    pub enabled: bool,
}
```

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NativeCurrency {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
}
```

Ethereum：

```toml
[[chains]]
chain_id = 1
name = "Ethereum"
short_name = "ETH"
rpc_url = ""
explorer_url = "https://etherscan.io"
enabled = true

[chains.native_currency]
name = "Ether"
symbol = "ETH"
decimals = 18
```

BNB Smart Chain：

```toml
[[chains]]
chain_id = 56
name = "BNB Smart Chain"
short_name = "BSC"
rpc_url = ""
explorer_url = "https://bscscan.com"
enabled = true

[chains.native_currency]
name = "BNB"
symbol = "BNB"
decimals = 18
```

不要在源代码中提交带 API Key 的 RPC URL。

---

# 9. RPC 连接要求

RPC 层使用 Alloy `ProviderBuilder`。

读取操作：

- `eth_chainId`
- `eth_getBalance`
- `eth_getTransactionCount`
- `eth_estimateGas`
- gas / fee related calls
- `eth_call`
- `eth_getTransactionReceipt`

写操作：

- signed transaction broadcast

连接后必须验证：

```text
configured_chain_id == eth_chainId()
```

若不一致：

- 标记 Network 状态为 `CHAIN ID MISMATCH`
- 禁止签名
- 禁止发送交易
- UI 显示期望 Chain ID 和实际 Chain ID

这一项是强制安全检查。

---

# 10. Keystore 与账户生命周期

## 10.1 第一次导入

流程：

```text
START
  ↓
No keystore found
  ↓
IMPORT PRIVATE KEY
  ↓
Validate 32-byte secp256k1 private key
  ↓
Derive EVM address
  ↓
User enters local wallet password twice
  ↓
Create standard encrypted keystore
  ↓
Write keystore atomically
  ↓
Clear input private key/password
  ↓
LOCKED
```

使用 Alloy 已提供的 local signer / encrypted keystore 能力。

不得创建自定义：

```text
AES(password, private_key)
```

格式。

## 10.2 文件权限

Unix/macOS：

- app data 目录：用户私有。
- keystore file：尽量设置 `0600`。
- 临时文件不得包含私钥。
- 使用 write-temp + fsync/rename 或等价原子写入方式。

Windows：

- 使用当前用户 AppData。
- 不放到项目目录。
- 不放到 Desktop/Documents。
- V1 不要求 DPAPI，但架构不得妨碍未来加入。

## 10.3 Unlock

```text
LOCKED
  ↓
password
  ↓
decrypt keystore
  ↓
PrivateKeySigner
  ↓
verify derived address
  ↓
UnlockedSession
```

`UnlockedSession` 是唯一持有 signer 的对象。

## 10.4 Lock

Lock 时：

1. drop signer。
2. drop provider-with-wallet，如果其内部持有 signer。
3. 清理 password buffer。
4. worker 进入 locked state。
5. UI 清除可执行交易确认状态。
6. 已加载余额/历史可以继续显示，因为这些不是秘密。
7. 所有写操作 disabled。

## 10.5 自动锁定

V1 实现一个简单 inactivity lock：

默认：

```text
15 minutes
```

可在 Settings 选择：

- 5 min
- 15 min
- 30 min
- Never

用户主动执行 `LOCK` 必须立即锁定。

---

# 11. Sensitive Data 安全规则

以下内容严禁进入日志：

- private key
- keystore password
- decrypted keystore bytes
- signer serialization
- mnemonic（即使 V1 没有）
- RPC API key
- Explorer API key

以下内容允许进入 Debug 日志：

- chain ID
- address
- tx hash
- recipient
- amount
- gas estimate
- error category

但是 Release 默认关闭详细日志。

禁止：

```rust
tracing::debug!("{:?}", signer);
tracing::debug!("{:?}", command);
```

因为某些 Command 含 secret。

所有 error chain 都要检查，避免库错误把密码或 URL API key完整输出。

实现一个 URL redactor：

```text
https://provider.example/v3/SECRETKEY
→
https://provider.example/v3/[REDACTED]
```

---

# 12. 余额查询

原生余额：

```text
address
  ↓
Provider::get_balance
  ↓
U256 wei
  ↓
format_units(decimals)
```

内部金额永远使用整数：

- `U256`
- token base units

禁止内部核心逻辑使用 `f64` 表示链上金额。

UI 输入：

```text
"0.125"
```

解析为：

```text
125000000000000000 wei
```

显示时再格式化。

必须编写 `amount.rs`：

```rust
parse_units_exact(input: &str, decimals: u8) -> Result<U256>
format_units_trimmed(value: U256, decimals: u8, max_display_decimals: usize) -> String
```

必须覆盖：

- `0`
- `0.000001`
- 18 decimals
- 超出 decimals 的小数输入
- 非法字符
- 极大 U256
- leading zeros

---

# 13. ERC-20 Token

V1 不做自动发现。

用户通过 Token Contract Address 手动添加。

添加 Token 时：

1. 校验 Address。
2. 对 contract 调用：
   - `symbol()`
   - `decimals()`
   - 可选 `name()`
3. 调 `balanceOf(wallet_address)`。
4. 展示确认：
   - Network
   - Contract
   - Symbol
   - Decimals
5. 用户确认后写入本地配置。

使用 Alloy `sol!` 生成最小 ERC-20 interface：

```solidity
interface IERC20Minimal {
    function name() external view returns (string);
    function symbol() external view returns (string);
    function decimals() external view returns (uint8);
    function balanceOf(address owner) external view returns (uint256);
    function transfer(address to, uint256 value) external returns (bool);
}
```

不要引入完整 OpenZeppelin ABI。

Token 唯一 ID：

```text
(chain_id, contract_address)
```

而不是 symbol。

---

# 14. Transfer 数据模型

```rust
pub enum AssetId {
    Native { chain_id: u64 },
    Erc20 {
        chain_id: u64,
        contract: Address,
    },
}
```

```rust
pub struct TransferRequest {
    pub asset: AssetId,
    pub to: Address,
    pub amount: U256,
}
```

UI 不传 gas、nonce、chain_id override。

这些字段由 backend 获取或生成。

---

# 15. Native Transfer 流程

```text
User:
to + amount
      ↓
PrepareTransfer
      ↓
Backend verifies current chain
      ↓
eth_chainId
      ↓
get balance
      ↓
get nonce
      ↓
build TransactionRequest
      ↓
estimate gas
      ↓
estimate fee
      ↓
produce TransferPreview
      ↓
UI confirmation
      ↓
ConfirmTransfer(preparation_id)
      ↓
Backend validates preview still valid
      ↓
sign locally
      ↓
broadcast
      ↓
tx hash
```

不要在 UI 点击 SEND 后直接签名。

必须有 **Prepare → Confirm → Broadcast** 两阶段。

---

# 16. Fee Model

不要假设所有 EVM 链完全一致。

定义：

```rust
pub enum FeeModel {
    Auto,
    Eip1559,
    Legacy,
}
```

ChainConfig V1 默认：

```text
Ethereum          Auto
BNB Smart Chain   Auto
```

`Auto`：

1. 让 Alloy Provider / fillers 优先根据节点能力构造适合的交易。
2. 若 provider/filler 返回明确不支持错误，再尝试 legacy fallback。
3. 不自行编写复杂 gas oracle。

交易确认页面展示：

EIP-1559：

```text
Gas Limit
Max Fee / Gas
Max Priority Fee / Gas
Maximum Network Fee
```

Legacy：

```text
Gas Limit
Gas Price
Maximum Network Fee
```

“Maximum Network Fee”仅作为上限/估计，不宣称等于最终实际费用。

---

# 17. TransferPreview

```rust
pub struct TransferPreview {
    pub preparation_id: Uuid,

    pub chain_id: u64,
    pub chain_name: String,

    pub from: Address,
    pub to: Address,

    pub asset: AssetDisplay,
    pub amount: U256,

    pub nonce: u64,
    pub gas_limit: u64,
    pub fee: FeePreview,

    pub estimated_max_fee_native: U256,
    pub balance_before: U256,

    pub created_at: Instant,
}
```

Preview 有效期建议：

```text
60 seconds
```

超过后 Confirm：

```text
PREVIEW EXPIRED
PLEASE REVIEW AGAIN
```

原因：nonce、gas 和 network 状态可能改变。

---

# 18. 交易确认页安全要求

确认窗口必须明确显示：

```text
SEND TRANSACTION
────────────────────────────────────────

NETWORK
Ethereum

CHAIN ID
1

FROM
0x...

TO
0x...

ASSET
ETH

AMOUNT
0.050000 ETH

NONCE
123

GAS LIMIT
21000

MAX NETWORK FEE
0.000...

TOTAL MAX
0.050...

────────────────────────────────────────

[ CANCEL ]              [ CONFIRM & SEND ]
```

ERC-20 额外显示：

```text
TOKEN CONTRACT
0x...
```

禁止只显示：

```text
Send 0.05 ETH?
```

---

# 19. ERC-20 Transfer

构造：

```text
IERC20Minimal.transfer(to, amount)
```

交易的：

- `to` = token contract
- `value` = 0
- calldata = `transfer(address,uint256)`

确认页必须同时显示：

```text
RECIPIENT
TOKEN CONTRACT
TOKEN SYMBOL
TOKEN AMOUNT
NETWORK
CHAIN ID
```

不能把 token contract 地址误当成 recipient 展示。

发送前使用 `eth_estimateGas`。

可选但推荐：

- 使用 `eth_call` 对相同 calldata 做一次 simulation。
- 若 simulation revert，阻止发送并显示可理解错误。

---

# 20. 交易状态

V1 状态：

```rust
pub enum TxStatus {
    Pending,
    Confirmed,
    Failed,
    Unknown,
}
```

发送后立即显示：

```text
PENDING
tx_hash
```

后台：

1. 获取 receipt。
2. receipt success → Confirmed。
3. receipt status failure → Failed。
4. timeout/network loss → 保持 Unknown/Pending，不宣称失败。

不要因为等待 receipt timeout 就告诉用户：

```text
Transaction failed
```

---

# 21. Transaction History 架构

标准 Ethereum JSON-RPC 不提供统一的：

```text
get_all_transactions_by_address(address)
```

接口。

因此必须抽象：

```rust
#[async_trait]
pub trait HistoryProvider: Send + Sync {
    async fn list_history(
        &self,
        chain: &ChainConfig,
        address: Address,
        page: u32,
        page_size: u32,
    ) -> Result<Vec<HistoryItem>, HistoryError>;
}
```

不得让 `HistoryService` 依赖 Etherscan-specific JSON struct。

---

# 22. Etherscan V2 Adapter

实现：

```text
EtherscanV2HistoryProvider
```

API：

```text
https://api.etherscan.io/v2/api
```

通过：

```text
chainid=<chain id>
module=account
action=txlist
```

获取 normal transactions。

如果实现 ERC-20 Activity，再增加对应 token transfer endpoint。

注意：

- Ethereum Mainnet API 可使用 Etherscan 支持方案。
- 截至 2026-08-28，Etherscan V2 的 BNB Smart Chain Free Tier 不开放。
- 因此 BNB History 不得被设计成必须依赖 Etherscan V2。
- 无 History API key 时，余额与发送功能仍必须完全可用。

---

# 23. HistoryProvider Fallback

允许配置：

```rust
pub enum HistoryBackend {
    None,
    EtherscanV2 {
        api_url: String,
        api_key: SecretConfigValue,
    },
    BlockscoutCompatible {
        api_url: String,
    },
}
```

V1 最低要求：

- EtherscanV2 adapter：必须实现。
- None adapter：必须实现。
- BlockscoutCompatible：可作为 Phase 2。

当 HistoryBackend=None：

Transactions 页面显示：

```text
TRANSACTION INDEXER NOT CONFIGURED

[ OPEN ADDRESS IN EXPLORER ]
```

并提供：

```text
https://explorer/address/<address>
```

即使交易历史服务不可用，钱包仍然可以工作。

---

# 24. HistoryItem

不要把 Explorer 原始 DTO 直接给 UI。

统一为：

```rust
pub struct HistoryItem {
    pub tx_hash: B256,
    pub timestamp: Option<DateTime<Utc>>,

    pub direction: Direction,
    pub kind: HistoryKind,

    pub from: Address,
    pub to: Option<Address>,

    pub asset: AssetDisplay,
    pub amount: Option<U256>,

    pub status: TxStatus,
}
```

```rust
pub enum Direction {
    In,
    Out,
    SelfTransfer,
    Contract,
}
```

```rust
pub enum HistoryKind {
    NativeTransfer,
    Erc20Transfer,
    ContractCall,
    Unknown,
}
```

---

# 25. Explorer URL

所有 URL 都通过 helper 构造：

```rust
fn explorer_tx_url(chain: &ChainConfig, hash: B256) -> Url;
fn explorer_address_url(chain: &ChainConfig, address: Address) -> Url;
```

禁止 UI 自己字符串拼接。

规则：

```text
{explorer_url}/tx/{hash}
{explorer_url}/address/{address}
```

点击：

```text
OPEN ↗
```

使用系统默认浏览器。

---

# 26. UI 信息架构

单窗口。

顶层只保留：

```text
OVERVIEW
SEND
TRANSACTIONS
SETTINGS
LOCK
```

无需复杂 Router。

推荐窗口初始尺寸：

```text
920 × 620
```

最小尺寸：

```text
720 × 480
```

---

# 27. 视觉方向

风格：

> Industrial × Hacker

不是 Web3 营销视觉。

要求：

- Dark-first
- 小圆角或接近直角
- 1px separator
- 信息密度较高
- 地址/Hash/数字使用 monospace
- 普通标签可以用 proportional font
- uppercase section labels
- 明确 Network / Chain ID / RPC 状态
- 不使用渐变
- 不使用玻璃拟态
- 不使用大面积插画
- 不使用 NFT 风格图形
- 不使用发光 neon decoration
- 不使用巨大卡片圆角
- 不需要 Logo

V1 不打包第三方字体文件。

使用 egui：

- `FontFamily::Proportional`
- `FontFamily::Monospace`

以后再决定是否加入 IBM Plex Sans / IBM Plex Mono。

---

# 28. Overview 页面

参考布局：

```text
┌───────────────────────────────────────────────────────┐
│ EVM WALLET                         ETHEREUM / CHAIN 1 │
├───────────────────────────────────────────────────────┤
│ ACCOUNT                                               │
│ 0x71D4...9E21                                  COPY  │
│                                                       │
│ NATIVE BALANCE                                        │
│ 1.284291 ETH                                          │
│                                                       │
│ TOKENS                                                │
│ USDT                                      428.320000  │
│ USDC                                       80.000000  │
│                                                       │
├───────────────────────────────────────────────────────┤
│ [ SEND ]  [ REFRESH ]      RPC ● 42ms       [ LOCK ] │
└───────────────────────────────────────────────────────┘
```

状态：

```text
● CONNECTED
● LOCKED
! CHAIN MISMATCH
! RPC ERROR
```

不要只用颜色表达状态，必须有文字或符号。

---

# 29. Send 页面

输入：

- Asset
- Recipient
- Amount

快捷：

- MAX

但 MAX 必须正确处理 gas：

Native asset：

```text
max_send = balance - estimated_fee - safety_margin
```

ERC-20：

```text
max_send = token_balance
```

且仍需检查原生币余额足够支付 gas。

如果 gas 资产余额不足：

```text
INSUFFICIENT ETH FOR NETWORK FEE
```

或：

```text
INSUFFICIENT BNB FOR NETWORK FEE
```

---

# 30. Recipient 校验

V1 只接受：

```text
0x + 40 hex
```

解析使用 Alloy `Address`。

ENS 暂不实现。

必须禁止：

- 空字符串
- 错误长度
- 非 hex
- zero address（默认阻止；可在未来做高级模式）

可选安全提醒：

如果 recipient == sender：

```text
YOU ARE SENDING TO YOUR OWN ADDRESS
```

需要额外确认。

---

# 31. Transactions 页面

表格：

```text
TIME       DIR   ASSET       AMOUNT        STATUS
16:23      OUT   ETH         -0.0500       CONFIRMED
14:52      IN    USDT       +120.0000      CONFIRMED
```

点击行：

右侧/弹窗显示：

```text
TX HASH
FROM
TO
BLOCK/TIME
STATUS
AMOUNT

[ OPEN IN EXPLORER ↗ ]
```

UI 不需要复刻 Explorer 的所有详情。

---

# 32. Settings 页面

只保留真正必要内容：

## Wallet

- Keystore path（只读）
- Auto lock duration
- Lock now

## Networks

每条 Chain：

- Enabled
- Name
- Chain ID
- RPC URL
- Explorer URL
- Test Connection

Test Connection 必须显示：

```text
RPC OK
LATENCY 43 ms
CHAIN ID 1
```

如果实际 chain ID 不同：

```text
CHAIN ID MISMATCH
EXPECTED 1
ACTUAL 56
```

## History

- Backend
- API URL
- API Key
- Test

API key 字段 masking。

---

# 33. 配置文件

推荐：

```text
config.toml
tokens.toml
keystore.json
```

配置里不存明文私钥或 wallet password。

RPC URL 可能本身包含 API key。

因此：

- UI 默认 mask query/path 中疑似 token。
- 日志调用 redactor。
- config 文件权限与 keystore 同目录，尽量限制当前用户。

---

# 34. 错误模型

不要将底层 `anyhow!("{:?}")` 直接显示给用户。

定义：

```rust
pub enum AppError {
    WalletLocked,
    InvalidPassword,
    InvalidPrivateKey,
    InvalidAddress,
    InvalidAmount,

    RpcUnavailable,
    ChainIdMismatch { expected: u64, actual: u64 },

    InsufficientBalance,
    InsufficientGasBalance,

    GasEstimationFailed,
    SimulationReverted,
    SigningFailed,
    BroadcastFailed,

    HistoryUnavailable,
    KeystoreReadFailed,
    KeystoreWriteFailed,

    Internal,
}
```

UI：

```text
Transaction could not be prepared.

Reason:
RPC CHAIN ID MISMATCH

Expected: 1
Actual: 56
```

Debug 细节可以在开发模式出现，但必须 redacted。

---

# 35. 网络超时与重试

读取 RPC：

- connect timeout
- request timeout
- 有限次数 retry

写交易：

- 不自动盲目重试 `sendRawTransaction`

因为第一次请求可能已经成功广播，但客户端没有收到响应。

正确逻辑：

```text
broadcast timeout
  ↓
state = UNKNOWN
  ↓
preserve signed tx hash if known
  ↓
query tx/receipt
```

避免重复发送语义混乱。

---

# 36. 本地 Pending 记录

当本机成功得到 tx hash 后，将最小信息存入：

```text
pending_transactions.json
```

内容：

```rust
pub struct LocalPendingTx {
    pub chain_id: u64,
    pub tx_hash: B256,
    pub created_at: DateTime<Utc>,
    pub asset: AssetDisplay,
    pub amount: U256,
    pub to: Address,
}
```

不保存 signed raw transaction。

这样即使 Explorer History API 不可用，刚刚从本钱包发送的交易仍能显示。

receipt 确认后更新状态。

---

# 37. Clipboard 规则

允许 Copy：

- public address
- transaction hash
- token contract address

禁止提供：

- Copy Private Key
- Export Plaintext Private Key

V1 甚至不需要实现私钥导出。

如果未来要做，必须单独设计安全流程。

---

# 38. Import Private Key UI

首次启动：

```text
IMPORT EXISTING EVM KEY

PRIVATE KEY
[ •••••••••••••••••••••••••••• ]

LOCAL WALLET PASSWORD
[ •••••••••••••• ]

CONFIRM PASSWORD
[ •••••••••••••• ]

[ IMPORT ]
```

说明：

```text
The private key is encrypted locally.
It is never sent to RPC or explorer services.
```

不要显示完整私钥回显。

---

# 39. 不做“安全幻觉”

文档、UI 和代码注释不得宣称：

- “绝对安全”
- “私钥永远不可能从内存恢复”
- “zeroize 可以防止所有内存攻击”

准确表述：

> The application minimizes plaintext secret lifetime and zeroizes owned secret buffers where practical.

Rust/zeroize 只能降低风险，不是 HSM。

---

# 40. Alloy 使用原则

应用层优先使用：

- `ProviderBuilder`
- `Provider`
- `PrivateKeySigner` / `LocalSigner`
- `EthereumWallet`
- `TransactionRequest`
- transaction fillers
- `sol!`

避免直接实现：

- transaction envelope encoding
- signature recovery
- RLP
- low-level JSON-RPC payload

只有测试/诊断时才允许进入更底层 API。

---

# 41. Provider 与 signer 分离

读操作 Provider：

```text
ReadProvider
```

可以在 Locked 状态存在。

写操作 Provider：

```text
SigningProvider
```

只有 Unlock 后创建。

建议：

```text
Locked:
    read_provider = Some(...)
    signing_provider = None

Unlocked:
    read_provider = Some(...)
    signing_provider = Some(provider + EthereumWallet)
```

Lock 时 drop signing_provider。

这样用户锁定钱包后仍可刷新公共余额和交易历史。

---

# 42. Network 切换

用户切换 Ethereum → BSC：

1. cancel/expire active TransferPreview。
2. 更新 current_chain。
3. 建立/切换 read provider。
4. 验证 `eth_chainId`。
5. 如果 unlocked，重新构造对应 signing provider。
6. 刷新 native balance。
7. 刷新该 chain token balances。
8. 刷新 history。

同一个 PrivateKeySigner 推导出的 EVM address 不变。

但 UI 必须重新显示：

```text
NETWORK
CHAIN ID
NATIVE SYMBOL
```

避免用户误以为跨链余额是同一资产池。

---

# 43. 不实现 Bridge

当用户在 Ethereum 页面填写一个 BSC 常用地址时：

软件无法知道用户是不是“想跨链”。

因此 V1 永远把交易解释为：

```text
send on CURRENT NETWORK
```

确认页醒目标注：

```text
THIS TRANSACTION WILL BE SENT ON:
ETHEREUM / CHAIN 1
```

这是一项安全要求。

---

# 44. 测试策略

## 44.1 Unit Tests

必须覆盖：

- amount parser
- amount formatter
- address parse
- chain config
- explorer URL
- token identity
- transaction direction
- secret Debug redaction
- RPC URL redaction
- transfer preview expiry

## 44.2 Integration Tests

使用 Anvil：

1. 启动本地链。
2. 创建 funded development account。
3. 查询余额。
4. 发 native transfer。
5. 等 receipt。
6. 验证余额变化。
7. 验证 chain ID mismatch protection。
8. 部署/加载一个简单 ERC-20 测试合约。
9. 查询 token balance。
10. 发 ERC-20 transfer。

所有集成测试只能使用开发 key。

严禁把真实主网私钥写入：

- fixture
- env example
- CI
- README
- test log

## 44.3 Manual Smoke Tests

- Sepolia
- BSC Testnet

确认：

- chain switch
- balance
- native transfer
- Explorer link

主网测试只允许小额人工测试，不加入自动测试。

---

# 45. Security Regression Checklist

每次 release：

```text
[ ] git grep PRIVATE_KEY
[ ] git grep known private-key patterns
[ ] no wallet password in tests
[ ] no production RPC API key committed
[ ] no secret in tracing output
[ ] chain ID verified before writes
[ ] transaction preview mandatory
[ ] preview expires
[ ] keystore not plaintext
[ ] wallet starts locked
[ ] lock destroys signer session
[ ] release build succeeds
[ ] tests pass
```

可增加：

```text
cargo audit
cargo deny
```

但依赖漏洞工具不替代代码审计。

---

# 46. Cargo Features 原则

Alloy 不要无脑启用所有 feature。

需要能力：

- provider HTTP
- local signer
- encrypted keystore
- contracts / sol bindings
- standard EVM RPC types

初期可以先用 Alloy 默认/essentials 使项目跑通。

功能稳定后再收缩 feature。

不要在第一天为了减少几 MB build size 花大量时间手工拆 crate。

---

# 47. App State

UI state 示例：

```rust
pub struct WalletApp {
    screen: Screen,

    wallet_state: WalletUiState,
    chain_state: ChainUiState,

    balances: BalanceUiState,
    history: HistoryUiState,

    send_form: SendFormState,
    transfer_preview: Option<TransferPreviewView>,

    settings: SettingsUiState,

    command_tx: Sender<WalletCommand>,
    event_rx: Receiver<WalletEvent>,
}
```

这里不得出现：

```rust
PrivateKeySigner
SecretKey
KeystorePassword
```

---

# 48. Worker State

```rust
pub struct WalletService {
    config: AppConfig,

    current_chain: ChainConfig,

    read_provider: Option<...>,
    session: Option<UnlockedSession>,

    history_provider: Box<dyn HistoryProvider>,
}
```

```rust
pub struct UnlockedSession {
    address: Address,
    signer: PrivateKeySigner,
    // optionally a provider/wallet built from signer
}
```

如果 Alloy concrete Provider 类型过于复杂：

- 可用 helper module 隔离 concrete type。
- 不要为了 trait object 强行引入不必要 abstraction。
- 保持 signer 只在 service 层。

---

# 49. Codex 编码规范

Codex 必须遵守：

1. `cargo fmt`
2. `cargo clippy --all-targets`
3. `cargo test`
4. 不使用 `unwrap()` 处理用户输入或网络返回。
5. 测试代码可以在明确安全的位置使用 `expect()`。
6. public core functions 返回 typed errors。
7. 金额不使用 float。
8. 不实现自定义 cryptography。
9. UI 不持有 signer。
10. 所有 network write 都经过 prepare/confirm。
11. 不偷偷加入 telemetry。
12. 不加入 analytics SDK。
13. 不加入 auto-update。
14. 不加入 WebView。
15. 不加入第三方 JS。

---

# 50. Codex 实施顺序

必须按 Phase 顺序推进。

每个 Phase：

```text
implement
→ cargo fmt
→ cargo check
→ cargo test
→ fix warnings/errors
→ commit-ready state
→ next phase
```

不要一次性生成整个钱包然后最后才编译。

---

# Phase 0 — Bootstrap

目标：

- Rust binary project
- eframe window
- basic dark theme
- modules skeleton
- CI-friendly build

完成标准：

```text
cargo run
```

出现：

```text
EVM WALLET
LOCKED
```

---

# Phase 1 — Core Models + Chain Config

实现：

- ChainConfig
- NativeCurrency
- AppConfig
- Ethereum / BSC defaults
- config load/save
- amount parser/formatter
- explorer URL helpers

测试完成后进入 Phase 2。

---

# Phase 2 — Read-only Wallet

不接私钥。

输入一个公共 Address，仅用于开发。

实现：

- RPC config
- connect
- chain ID verify
- native balance
- RPC status
- latency
- Ethereum/BSC switch

UI：

```text
ACCOUNT
NETWORK
BALANCE
RPC STATUS
```

这个阶段禁止做 signing。

目的：

> 先证明 Chain / RPC / UI 架构成立。

---

# Phase 3 — Keystore

实现：

- private key import
- encrypted keystore creation
- unlock
- lock
- signer only in worker
- auto-lock
- secret zeroizing
- keystore permissions

测试：

```text
import dev key
→ restart
→ unlock
→ same address
→ lock
```

此时还不发送交易。

---

# Phase 4 — Native Transfer

实现：

- Send form
- PrepareTransfer
- chain verification
- nonce
- gas estimate
- fee estimate
- TransferPreview
- confirmation modal/page
- sign
- broadcast
- tx hash
- receipt status
- local pending tx

只先支持 native currency。

完成标准：

Anvil native transfer integration test 通过。

---

# Phase 5 — Explorer + History

实现：

- explorer URL
- open tx
- open address
- HistoryProvider
- Etherscan V2
- pagination
- graceful HistoryUnavailable

如果 BNB history 没有可用 API：

> 允许显示 History backend unavailable，同时保留 Explorer 打开功能。

不得因此阻塞 release。

---

# Phase 6 — ERC-20

实现：

- custom token add
- `symbol`
- `decimals`
- `balanceOf`
- token balances
- `transfer`
- prepare/simulation
- token transfer confirmation
- ERC-20 integration test

---

# Phase 7 — UI Polish

最后才做视觉。

目标：

```text
Industrial × Hacker
```

调整：

- spacing
- grid
- typography
- status bar
- table
- keyboard navigation
- modal consistency

不要在核心能力完成前花时间制作复杂主题。

---

# Phase 8 — Security Review

执行：

- audit secret lifetime
- audit logs
- audit config
- chain mismatch tests
- failure-path tests
- transaction preview tests
- file permission review
- dependency audit
- Release build smoke

然后才允许进行小额主网人工测试。

---

# 51. MVP 验收标准

以下全部满足才算 MVP 完成：

## Wallet

- [ ] 首次启动可导入 EVM private key
- [ ] private key 不明文落盘
- [ ] 重启后可从 encrypted keystore 解锁
- [ ] 启动默认 Locked
- [ ] Lock 后无法签名
- [ ] UI state 不持有 signer

## Network

- [ ] Ethereum chain 1
- [ ] BSC chain 56
- [ ] Network switch
- [ ] RPC chain ID validation
- [ ] chain mismatch blocks transaction

## Balance

- [ ] native balance
- [ ] custom ERC-20 balance
- [ ] no floating-point amount core logic

## Send

- [ ] native send
- [ ] ERC-20 send
- [ ] gas estimate
- [ ] mandatory transaction preview
- [ ] chain ID visible
- [ ] recipient visible
- [ ] token contract visible for ERC-20
- [ ] local signing
- [ ] tx hash returned
- [ ] pending/confirmed/failed state

## History

- [ ] HistoryProvider abstraction
- [ ] Etherscan V2 adapter
- [ ] history failure does not break wallet
- [ ] transaction explorer link
- [ ] address explorer link
- [ ] locally sent pending transactions visible

## Quality

- [ ] `cargo fmt`
- [ ] `cargo clippy`
- [ ] `cargo test`
- [ ] Anvil integration tests
- [ ] no committed real secrets
- [ ] Release build

---

# 52. 第一版 UI 草图

```text
┌────────────────────────────────────────────────────────────┐
│ EVM WALLET                         ETHEREUM / CHAIN 001    │
├────────────────────────────────────────────────────────────┤
│ OVERVIEW   SEND   TRANSACTIONS   SETTINGS                 │
├────────────────────────────────────────────────────────────┤
│                                                            │
│ ACCOUNT                                                    │
│ 0x71D482F9...12AC                                    COPY │
│                                                            │
│ NATIVE                                                     │
│ 1.284291 ETH                                               │
│                                                            │
│ TOKENS                                                     │
│ USDT                                         428.320000    │
│ USDC                                          80.000000    │
│                                                            │
├────────────────────────────────────────────────────────────┤
│ [ SEND ] [ REFRESH ]     RPC ● 42ms    UNLOCKED  [ LOCK ] │
└────────────────────────────────────────────────────────────┘
```

Send：

```text
┌ SEND TRANSACTION ──────────────────────────────────────────┐
│                                                           │
│ NETWORK       Ethereum / Chain 1                          │
│ ASSET         ETH                                         │
│                                                           │
│ RECIPIENT     [ 0x...                                  ]  │
│ AMOUNT        [ 0.050000                               ]  │
│                                                           │
│                                      [ REVIEW TRANSFER ]  │
└───────────────────────────────────────────────────────────┘
```

Review：

```text
┌ REVIEW TRANSACTION ────────────────────────────────────────┐
│                                                           │
│ NETWORK            Ethereum                               │
│ CHAIN ID           1                                      │
│ FROM               0x71D4...12AC                          │
│ TO                 0x892A...10DD                          │
│ ASSET              ETH                                    │
│ AMOUNT             0.050000 ETH                           │
│ NONCE              123                                    │
│ GAS LIMIT          21000                                  │
│ MAX NETWORK FEE    0.000024 ETH                           │
│                                                           │
│ [ CANCEL ]                           [ CONFIRM & SEND ]    │
└───────────────────────────────────────────────────────────┘
```

---

# 53. README 中必须写明的安全边界

README 必须明确：

1. 这是一个 Minimal EVM wallet。
2. V1 只支持 EVM network。
3. Network switch 不是 Bridge。
4. 私钥本地加密保存。
5. 签名在本机完成。
6. RPC/Explorer 是外部服务，可以看到用户查询的地址/IP 等网络元数据。
7. 软件没有经过专业安全审计时，不应存放大额资产。
8. 测试必须优先使用 Anvil/Testnet。
9. 用户必须核对交易确认页上的 Chain ID、Recipient、Amount。

---

# 54. SECURITY.md

至少包含：

```text
Threat model
Secret handling
Keystore format
RPC trust assumptions
Explorer/indexer privacy
Logging policy
Dependency policy
Reporting security issues
```

特别说明：

RPC 是不可信输入。

RPC 可以：

- 返回错误余额
- 错误 gas estimate
- 错误 chain data
- unavailable

因此：

- chain ID 必须验证。
- destination/amount 来源于用户输入，不得由 RPC 修改。
- signing intent 由本地代码构造。
- 用户确认页面以本地 transaction intent 为准。

---

# 55. 后续扩展点，但 V1 不实现

架构可以预留：

```rust
trait SignerBackend
```

未来可加入：

- Ledger
- Trezor
- ESP32 hardware signer
- remote/KMS signer

但 V1 不要为了未来功能过度抽象。

当前优先：

```text
Local encrypted keystore
```

如果 Alloy 的 signer trait 已能自然替换 signer，则直接利用 Alloy 抽象，不再包一层无意义 wrapper。

---

# 56. Codex 最终交付物

Codex 完成后必须提供：

```text
1. 完整 Rust source
2. Cargo.toml / Cargo.lock
3. README.md
4. SECURITY.md
5. chains.example.toml
6. unit tests
7. Anvil integration tests
8. screenshots 可选
9. release build instructions
10. 已知限制列表
```

README build：

```bash
cargo build --release
```

运行：

```bash
cargo run --release
```

---

# 57. Codex 开工指令

将下面的要求视作顶级实施约束：

> Implement this specification incrementally. Start at Phase 0 and proceed in order. After every phase, run formatting, compilation and tests, and fix all issues before continuing. Do not redesign the product into a browser wallet, do not add WebView/JavaScript, do not implement custom cryptography, and do not broaden the scope beyond the explicit MVP. Keep the signer and plaintext secrets out of egui application state. All transaction writes must use a prepare/review/confirm flow and must verify the connected chain ID before signing.

如果某项第三方 API 在当前版本发生变化：

1. 查官方 crate/API 文档。
2. 在不改变 architecture/security boundary 的情况下适配。
3. 将变化记录到 `README.md -> Implementation Notes`。
4. 不允许因为 API 变化删除安全检查。

---

# 58. Codex 第一条实际任务

Codex 第一步只做：

```text
Phase 0 + Phase 1
```

即：

- 初始化 Rust project
- 加入 eframe/egui
- 建立上述核心目录
- 建立 dark industrial theme
- 实现 ChainConfig
- 实现 Ethereum/BSC metadata
- 实现 amount parse/format
- 实现 explorer URL helper
- 写对应 unit tests
- `cargo fmt`
- `cargo clippy`
- `cargo test`
- `cargo run`

确认 Phase 0 + Phase 1 稳定后，再进入 Phase 2。

不要第一条指令就生成全部 Phase。

---

# 59. 官方技术参考

实现时优先阅读官方资料：

- Alloy: https://alloy.rs/
- Alloy Installation: https://alloy.rs/introduction/installation/
- Alloy Providers: https://alloy.rs/rpc-providers/introduction/
- Alloy Transactions: https://alloy.rs/transactions/introduction/
- Alloy Signers / EthereumWallet: https://alloy.rs/guides/signers-vs-ethereum-wallet/
- Alloy Keystore Signer: https://alloy.rs/examples/wallets/keystore_signer/
- eframe: https://docs.rs/eframe/latest/eframe/
- egui: https://docs.rs/egui/latest/egui/
- zeroize: https://docs.rs/zeroize/latest/zeroize/
- Etherscan V2: https://docs.etherscan.io/
- Etherscan Supported Chains: https://docs.etherscan.io/supported-chains
- BNB Smart Chain developer docs: https://docs.bnbchain.org/bnb-smart-chain/

---

# 60. 最终设计原则

如果实现过程中需要做取舍，按下面顺序决策：

```text
1. 不泄露私钥
2. 不签错链
3. 不签错交易
4. 行为可预测
5. 代码简单可审计
6. 错误状态明确
7. UI 信息清楚
8. 功能丰富
9. 视觉效果
```

这个钱包的定位不是：

> “一个功能很多的 Web3 平台”

而是：

> “一个能够可靠查看资产并签发普通 EVM 转账的桌面工具。”

任何不服务于这个目标的功能都不应该进入 V1。
