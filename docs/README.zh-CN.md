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
    let stats = client.index_directory("src").await?;
    println!("已索引 {} 个文件", stats.indexed);
    
    // 搜索符号
    let results = client.search("MyStruct", 10).await?;
    for symbol in results {
        println!("找到: {} 在第 {} 行", symbol.name, symbol.start_line);
    }
    
    Ok(())
}
```

## 示例

查看 `examples/` 目录获取完整示例:

```bash
# 基础使用演示
cargo run --example basic_usage

# 高级分析（调用图、引用）
cargo run --example analysis_demo

# 真实场景集成
cargo run --example realworld_scenarios

# 性能测试
cargo run --example performance_demo
```

## 完整使用指南

### 1. 客户端初始化

```rust
use navisage::NavisageClient;

let client = NavisageClient::builder()
    .database_path("./my_project.db")  // 必需：索引存储位置
    .cache_size(500)                   // 可选：搜索结果缓存大小
    .build()
    .await?;
```

### 2. 索引

```rust
// 完整目录索引
let stats = client.index_directory("./src").await?;
println!("已索引: {}, 更新: {}, 跳过: {}", 
         stats.indexed, stats.updated, stats.skipped);

// 增量索引（仅索引变更文件）
let stats = client.index_incremental("./src").await?;
```

### 3. 搜索与查询

```rust
// 按名称搜索符号
let results = client.search("MyFunction", 10).await?;

// 查找符号的所有引用
let usages = client.find_usages("MyStruct").await?;

// 获取符号上下文
let context = client.get_context("symbol:abc123", 5).await?;

// 获取符号定义详情
let definition = client.get_definition("symbol:abc123").await?;
```

### 4. 调用图分析

```rust
use navisage::ThingExt;

// 获取函数的调用图
let symbols = client.search("my_function", 1).await?;
if let Some(symbol) = symbols.first() {
    if let Some(id) = &symbol.id {
        let id_str = format!("symbol:{}", id.clean_id());
        let graph = client.get_call_graph(&id_str).await?;
        
        println!("调用者: {}", graph.callers.len());
        println!("被调用者: {}", graph.callees.len());
    }
}
```

### 5. 数据库统计

```rust
let stats = client.stats().await?;
println!("总符号数: {}", stats.total_symbols);
println!("总文件数: {}", stats.total_files);
println!("按类型分类: {:?}", stats.symbols_by_kind);
```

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
