# README-WAKE — ClosedXML.Parser

> V1 ｜ 更新：2026-12-22 06:12（Asia/Shanghai）

## 定位

`projects/copy-rust/` 是 copy/移植相关工作的分类目录（管理根目录），本仓库为其下的 **ClosedXML.Parser** fork。

- **ClosedParser**（NuGet 包名 `ClosedXML.Parser`）：ClosedXML 团队的 **Excel 公式解析器**（.NET）。把 OOXML 存储的公式文本按 [MS-XLSX 2.2.2 Formulas](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/2c5dee00-eff2-4b22-92b6-0738acd4475e) 语法解析成**抽象语法树（AST）**，供后续求值；不是公式计算引擎本身。
- 目标：性能优先（上游在 Enron 数据集上测得约 1.9 μs/公式，递归下降解析器 + DFA 词法器）、面向求值、同时支持 **A1 / R1C1** 两种引用记法，并能处理结构化引用、lambda（`LAMBDA`/`LET`）等。
- 用法：实现 `IAstFactory<TScalarValue, TNode>`，再调 `FormulaParser<TScalarValue, TNode>.CellFormulaA1("Sum(A1, 2)", astFactory)` 或 `CellFormulaR1C1(...)`。
- 适用范围：解析**文件里存储的**公式，不是 GUI 展示的公式（如 `_xlfn.IFS`、结构化引用里的 `[#This Row]`）；外部引用只接受 `[5]` 形式的索引。

## Fork 信息

| 项 | 值 |
|----|----|
| 上游 upstream | https://github.com/ClosedXML/ClosedXML.Parser |
| GitHub fork origin | https://github.com/weikejia123/ClosedXML.Parser |
| Gitea（南宁 111） | `http://10.168.1.111:13000/DZSOFT/ClosedXML.Parser`（例行推送目标，私有库） |
| 本地路径 | `projects/copy-rust/ClosedXML.Parser/`（**独立 git**，不属于上级目录 repo） |
| 默认分支 | `develop`（上游默认分支，非 `main`；保持纯净） |
| 开发分支 | `wkj-001-20261222-init`（本地修改 / 文档提交于此） |
| 许可 | **MIT**（Copyright (c) 2023, Jan Havlíček） |
| fork 基线 | `develop@fa7daca`（2025-10-22 `Deduplicate code`，上游 HEAD；上游最新 tag `2.0.0`；`PackageVersion` 2.0.0） |
| 上游热度 | ★14 / fork 9 / open issues 8（2026-12-22 API） |
| 仓库规模 | 268 commits / 162 跟踪文件 / 工作区约 35 MB（`.git` 约 8.3 MB） |

## 分支与同步

- 本地修改一律在 `wkj-001-20261222-init` 上提交；`develop` 保持与上游一致。
- 例行推送只推 `gitea`（南宁 111 `DZSOFT/ClosedXML.Parser`），**不推 GitHub**；仅向上游提 PR 时才推 GitHub fork。
- 同步上游：`git fetch upstream && git merge upstream/develop`（在开发分支上合并）。
- 如需默认分支 `develop` 也同步到 111：`git push gitea develop`（仅在 `develop` 干净时执行）。

## 项目自身结构

| 路径 | 说明 |
|------|------|
| `src/ClosedXML.Parser/` | 主库（`netstandard2.0;netstandard2.1`，C# 10，NuGet 包 `ClosedXML.Parser`）：`FormulaParser.cs`、`IAstFactory.cs`、`TokenParser.cs`、`ReferenceParser.cs`、`FormulaConverter.cs`、`CopyVisitor.cs`、`RefModVisitor.cs`，`Pratt/`（递归下降解析器与 parselet）、`Rolex/`（DFA 词法器源码 + 生成的 `RolexA1Dfa.cs` / `RolexR1C1Dfa.cs`） |
| `src/ClosedXML.Parser.Ast/` | AST 节点定义 |
| `src/ClosedXML.Parser.Function/` | 函数相关辅助定义 |
| `src/ClosedXML.Parser.Tests/` | 测试工程（`net8.0`，xUnit；含 `AntlrCompatibilityTests`、`AstFactoryTests`、`ConstantParsingTests`、`DataSetTests`、`FormulaConverterToA1Tests`、`FormulaConverterToR1C1Tests`、`FunctionTests`、`ReferenceTests` 等，`data/` 下有 Enron 公式数据集） |
| `src/ClosedXML.ANTLR/` | ANTLR4 语法源（`FormulaLexer.g4` / `FormulaParser.g4`）＋生成的 C# 解析器；`Program.cs` 是读取 `c:\Temp\formulas.txt` 的性能对比脚手架，非日常入口 |
| `src/ClosedXML.Parser.Web/` | 纯静态 AST 可视化页面（`index.html` + `js/` + `css/`），线上版 https://parser.closedxml.io |
| `src/ClosedXML.Parser.sln` | 解决方案入口（CI 的 restore/build/test 都指向它） |
| `src/ClosedXML.Parser.snk` | 测试工程强名称签名密钥（已验证可公开在仓库里的上游文件） |
| `MS-XLSX-parser-grammar.abnf` | 上游摘录的 MS-XLSX 公式语法（ABNF） |
| `ident-sheet-first.txt` / `ident-sheet-next.txt` / `work.txt` | 体积较大的词法/标识符清单与工作文本（数百 KB 级） |
| `global.json` | 要求 .NET SDK `8.0.100`（`rollForward: feature`） |
| `.github/workflows/` | `dotnet.yml`（push/PR 到 `develop`：restore → build → test，Ubuntu + .NET 8.0.x）与 `release.yml` |

## 构建与测试

CI 的命令：

```bash
dotnet restore src/ClosedXML.Parser.sln
dotnet build --no-restore src/ClosedXML.Parser.sln
dotnet test --no-build --verbosity normal src/ClosedXML.Parser.sln
```

- 需要 **.NET 8 SDK**（`global.json` 锁 `8.0.100`，允许 feature 滚动）；测试目标 `net8.0`，主库目标 `netstandard2.0` / `netstandard2.1`。
- **本机现状（2026-12-22 检查）**：`command -v dotnet` 无输出，**未安装 .NET SDK**，因此未在本机执行 restore/build/test；要本地编译需先装 .NET 8 SDK（如 `brew install --cask dotnet-sdk`，装完 `dotnet --version` 验证）。
- 解析器本体是纯 C#，无本地原生依赖；`ClosedXML.ANTLR` 工程引用 `Antlr4.Runtime.Standard 4.13.1`，测试工程引用 `xunit 2.4.2`、`CsvHelper 30.0.1`、`JetBrains.Annotations 2022.3.1`、`Microsoft.NET.Test.Sdk 17.5.0`。

## 上游设计与取舍（摘自上游 README）

- 语法以 ANTLR4 `.g4` 为**事实源**，但真正跑的是手写**递归下降解析器**（Pratt）+ 生成式 DFA 词法器：上游称在 Enron 数据集（946,320 条公式）上 ANTLR 词法约 3.2 s、ANTLR 解析约 11 s；RDS 解析约 700 ms；完整跑批（含词法）1838 ms、约 1.942 μs/公式。
- 与 XLParser 的差异：更快（XLParser 用大量正则）、直接产出 AST（XLParser 产 CST 再转换）、支持 lambda 与 R1C1。
- 解析器把「文件内公式」当输入，不兼容一些第三方软件展示层语法（如 `[1]!'Some name'`）；这是设计边界，不是 bug。
- 上游项目优先级标注为「low」：长期看是 XLParser 的替代方向，而非活跃迭代中的核心库，接手上游更新前先看 commit 活跃度。

## 关联

- 官方仓库：https://github.com/ClosedXML/ClosedXML.Parser
- GitHub fork：https://github.com/weikejia123/ClosedXML.Parser
- Gitea 备份：http://10.168.1.111:13000/DZSOFT/ClosedXML.Parser
- 同族项目：ClosedXML（Excel 读写库，本解析器的下游消费者）
- 工作根 fork 映射表：`projects/my-forks/README.md`
