# Navisage

[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](../README.md) | [简体中文](README.zh-CN.md) | **日本語**

> Tree-sitter と SurrealDB を活用した、高速な Rust コードインデックスおよび検索エンジン。

## 機能

- 🚀 **高性能** - インテリジェントキャッシングで 2000 倍以上の高速化
- 🔍 **スマート検索** - 大文字小文字を区別しないファジーシンボル検索
- 📊 **豊富なメタデータ** - シグネチャ、ドキュメント、関係性の抽出
- 🗂️ **多言語対応** - 拡張可能なプログラミング言語サポート
- 💾 **組み込みデータベース** - SurrealDB + RocksDB、外部サービス不要
- ⚡ **インクリメンタル更新** - 変更されたファイルの高速再インデックス
- 🎯 **型安全** - ゼロコスト抽象化による完全な Rust 型安全性

## クイックスタート

### インストール

`Cargo.toml` に追加:

```toml
[dependencies]
navisage = "0.1"
```

### 基本的な使い方

```rust
use navisage::NavisageClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // クライアントの作成
    let client = NavisageClient::builder()
        .database_path("./codebase.db")
        .cache_size(500)
        .build()
        .await?;
    
    // プロジェクトのインデックス作成
    let stats = client.index_directory("src").await?;
    println!("{} ファイルをインデックスしました", stats.indexed);
    
    // シンボルの検索
    let results = client.search("MyStruct", 10).await?;
    for symbol in results {
        println!("発見: {} ({}行目)", symbol.name, symbol.start_line);
    }
    
    Ok(())
}
```

## サンプル

`examples/` ディレクトリの完全なサンプルを参照:

```bash
# 基本的な使い方のデモ
cargo run --example basic_usage

# 高度な分析（コールグラフ、参照）
cargo run --example analysis_demo

# 実世界のシナリオ統合
cargo run --example realworld_scenarios

# パフォーマンステスト
cargo run --example performance_demo
```

## 包括的な使用ガイド

### 1. クライアントの初期化

```rust
use navisage::NavisageClient;

let client = NavisageClient::builder()
    .database_path("./my_project.db")  // 必須: インデックスの保存場所
    .cache_size(500)                   // オプション: 検索結果のキャッシュサイズ
    .build()
    .await?;
```

### 2. インデックス作成

```rust
// ディレクトリ全体のインデックス作成
let stats = client.index_directory("./src").await?;
println!("インデックス作成: {}, 更新: {}, スキップ: {}", 
         stats.indexed, stats.updated, stats.skipped);

// インクリメンタルインデックス（変更されたファイルのみ）
let stats = client.index_incremental("./src").await?;
```

### 3. 検索とクエリ

```rust
// 名前でシンボルを検索
let results = client.search("MyFunction", 10).await?;

// シンボルのすべての使用箇所を検索
let usages = client.find_usages("MyStruct").await?;

// シンボルのコンテキストを取得
let context = client.get_context("symbol:abc123", 5).await?;

// シンボルの定義詳細を取得
let definition = client.get_definition("symbol:abc123").await?;
```

### 4. コールグラフ分析

```rust
use navisage::ThingExt;

// 関数のコールグラフを取得
let symbols = client.search("my_function", 1).await?;
if let Some(symbol) = symbols.first() {
    if let Some(id) = &symbol.id {
        let id_str = format!("symbol:{}", id.clean_id());
        let graph = client.get_call_graph(&id_str).await?;
        
        println!("呼び出し元: {}", graph.callers.len());
        println!("呼び出し先: {}", graph.callees.len());
    }
}
```

### 5. データベース統計

```rust
let stats = client.stats().await?;
println!("総シンボル数: {}", stats.total_symbols);
println!("総ファイル数: {}", stats.total_files);
println!("種類別: {:?}", stats.symbols_by_kind);
```

## アーキテクチャ

Navisage はレイヤードアーキテクチャを使用:

```
┌─────────────────────────────────────┐
│      NavisageClient (API)           │
├─────────────────────────────────────┤
│ インデクサ │ クエリエンジン │ キャッシュ │
├─────────────────────────────────────┤
│      ストレージ (SurrealDB)          │
├─────────────────────────────────────┤
│      Tree-sitter パーサー            │
└─────────────────────────────────────┘
```

**主要コンポーネント**:
- **Tree-sitter**: 高速インクリメンタルパース
- **SurrealDB**: 組み込みグラフデータベース
- **Builder パターン**: 柔軟な設定
- **Trait ベース**: 依存性注入のサポート

詳細なアーキテクチャドキュメントは [データアーキテクチャ](data_architecture.md) を参照してください。

## API 概要

### コアメソッド

```rust
// インデックス作成
client.index_directory("src").await?;
client.index_incremental("src").await?;
client.update_file("src/main.rs").await?;

// 検索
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

## パフォーマンス

navisage 自身のコードベースで測定されたパフォーマンス (13 ファイル、139 シンボル):

- **インデックス作成**: 完全なコードベースで約 100ms
- **検索 (コールド)**: 8.3ms
- **検索 (キャッシュ済み)**: 4.5µs ⚡
- **キャッシュ高速化**: 2074 倍

## 貢献

貢献を歓迎します！お気軽にプルリクエストを送信してください。

## ライセンス

このプロジェクトは MIT ライセンスの下でライセンスされています - 詳細は [LICENSE](../LICENSE) ファイルを参照してください。

## 謝辞

- [Tree-sitter](https://tree-sitter.github.io/) - インクリメンタルパースフレームワーク
- [SurrealDB](https://surrealdb.com/) - マルチモデルデータベース
- [Rayon](https://github.com/rayon-rs/rayon) - データ並列ライブラリ
