# Navisage

[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](../README.md) | **简体中文** | [日本語](README.ja-JP.md)

> 基于 Tree-sitter 和 SurrealDB 的高性能 Rust 代码索引和搜索引擎。

## 特性

- 🚀 **高性能** - 智能缓存实现 2000 倍以上加速
- 🔍 **智能搜索** - 大小写不敏感的模糊符号搜索
- 📊 **丰富元数据** - 提取签名、文档、关系
- 🗂️ **多语言支持** - 可扩展的编程语言支持
- 💾 **嵌入式数据库** - 使用 SurrealDB + RocksDB，无需外部服务
- ⚡ **增量更新** - 快速重新索引修改的文件
- 🎯 **类型安全** - 完整的 Rust 类型安全与零成本抽象

## 快速开始

### 安装

添加到 `Cargo.toml`:

```toml
[dependencies]
navisage = "0.1"
```

### 基本用法

```rust
use navisage::NavisageClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 创建客户端
    let client = NavisageClient::builder()
        .database_path("./codebase.db")
        .cache_size(500)
        .build()
        .await?;
    
    // 索引您的项目
    let stats = client.index_incremental("src").await?;
    println!("已索引 {} 个文件", stats.total_files);
    
    // 搜索符号
    let results = client.search("MyStruct", 10).await?;
    for symbol in results {
        println!("找到: {} 在第 {} 行", symbol.name, symbol.start_line);
    }
    
    Ok(())
}
```

## 示例

运行综合演示:

```bash
cargo run --example showcase
```

展示所有 Navisage 功能，包括:
- 索引和增量更新
- 符号搜索和过滤
- 代码结构分析
- 关系发现
- 统计和指标
- 性能测试

## 架构

Navisage 使用分层架构:

```
┌─────────────────────────────────────┐
│      NavisageClient (API)           │
├─────────────────────────────────────┤
│  索引器  │  查询引擎  │ 缓存         │
├─────────────────────────────────────┤
│      存储层 (SurrealDB)             │
├─────────────────────────────────────┤
│      Tree-sitter 解析器             │
└─────────────────────────────────────┘
```

**核心组件**:
- **Tree-sitter**: 快速增量解析
- **SurrealDB**: 嵌入式图数据库
- **Builder 模式**: 灵活配置
- **基于 Trait**: 支持依赖注入

详细架构文档请参阅 [数据架构](data_architecture.md)。

## API 概览

### 核心方法

```rust
// 索引
client.index_directory("src").await?;
client.index_incremental("src").await?;
client.update_file("src/main.rs").await?;

// 搜索
client.search("function", 10).await?;
client.list_symbols_by_kind("struct_item", 100).await?;

// 分析
client.get_definition("symbol_id").await?;
client.get_context("symbol_id", 5).await?;
client.get_related("symbol_id").await?;

// 管理
client.stats().await?;
client.remove_file("old.rs").await?;
client.vacuum().await?;
```

## 性能

在 navisage 自身代码库上测量的性能 (13 个文件, 139 个符号):

- **索引**: 完整代码库 ~100ms
- **搜索 (冷)**: 8.3ms
- **搜索 (缓存)**: 4.5µs ⚡
- **缓存加速**: 2074 倍

## 贡献

欢迎贡献！请随时提交 Pull Request。

## 许可证

本项目采用 MIT 许可证 - 详见 [LICENSE](../LICENSE) 文件。

## 致谢

- [Tree-sitter](https://tree-sitter.github.io/) - 增量解析框架
- [SurrealDB](https://surrealdb.com/) - 多模型数据库
- [Rayon](https://github.com/rayon-rs/rayon) - 数据并行库
