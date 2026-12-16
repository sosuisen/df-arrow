# 描画関数のテンプレート

[English](README.md)

[sss-zine](https://github.com/sosuisen/sss-zine)の**描画関数**を作るための、テンプレートです。
描画関数は、プラグインです。利用者からいくつかの値を受け取り、図形をSVGで返します。
Rustで書きます。プラグインのファイルは、WebAssemblyのファイルです。

テンプレートには、見本が1つ入っています。星です。これを、自分の描画関数に書き換えます。

## 必要なもの

- rustupで入れた[Rust](https://rustup.rs/)。このフォルダーで初めてcargoを実行すると、rustupが、決まった版とWebAssemblyのターゲットを自分で入れます。
- Git。
- Windowsでは、Visual StudioのC++のビルドツール。Rustのインストーラーが、入れ方を案内します。
- Linuxでは、プレビューのために、Skiaが使うライブラリ。Ubuntuでは、次のとおりです。

  ```
  sudo apt-get install libfontconfig1-dev libfreetype-dev libegl-dev libgl-dev libgles-dev libwayland-dev
  ```

## 始め方

1. GitHubで**Use this template**を押して、自分のリポジトリを作ります。それをクローンします。
2. 見本のプレビューを開きます。

   ```
   cargo preview
   ```

   窓が開きます。右に入力欄が、左に絵が出ます。
   値を変えると、絵が描き直されます。
   数のフィールドのラベルの横には、その範囲が出ます。
   絵のまわりの線は、絵の枠です。「Stretch to the window」を押して、窓の形を変えてみてください。アプリも、同じように絵を伸び縮みさせます。

3. `src/lib.rs`を、自分の描画関数に書き換えます。見るには、プレビューを閉じて、もう一度`cargo preview`を実行します。
4. `Cargo.toml`の`[package]`の部分を書き換えます。名前、版、作者、ライセンスです。
5. プラグインのファイルを作ります。

   ```
   cargo wasm
   ```

   `dist/<名前>.wasm`を作り、アプリが動かすのと同じ方法で確かめます。
   確かめに通らないときは、どの確かめかを知らせ、ファイルを書きません。
   初めての実行は、数分かかります。

6. プラグインのファイルを、sss-zineのプラグインのフォルダーへ写します。
   方法は2つあります。

   プレビューの窓から写すには、右の列の一番上の**Export**を押します。
   プレビューは、`cargo wasm`を実行し、ファイルを、ホームのフォルダーの`.sss-zine/drawing-functions`へ写します。
   ボタンの左の欄にサブフォルダーを書くと、その下へ写します。欄の下に、写す先のフォルダーが出ます。
   終わると、写したファイルの場所か、失敗の理由が、窓に出ます。`cargo wasm`の出力は、プレビューを起動した端末に出ます。

   端末から写すには、スクリプトを使います。

   ```
   ./install.sh            # macOSとLinux
   .\install.ps1           # Windows
   ```

   スクリプトは、`cargo wasm`を実行し、ファイルを、ホームのフォルダーの`.sss-zine/drawing-functions`へ写します。
   サブフォルダーを渡すと、アプリのメニューの中の置き場所を選べます。

   ```
   ./install.sh shapes/stars
   ```

   サブフォルダーは、プラグインのフォルダーの下の場所で、名前の間を`/`で区切ります。
   スクリプトは、`..`、`\`、`:`を含む名前と、`/`か`-`で始まる名前を、断ります。

   Windowsがスクリプトを実行させないときは、次のように起動します。

   ```
   powershell -ExecutionPolicy Bypass -File .\install.ps1 shapes/stars
   ```

   sss-zineを起動し直します。図形を追加するメニューに、自分の描画関数が出ます。

## 変えるものと、変えないもの

| 場所 | あなたは | 中身 |
| --- | --- | --- |
| `src/` | 変える | 自分の描画関数。コードは、すべてここに書きます。 |
| `Cargo.toml`の`[package]` | 変える | プラグインの名前、版、作者、ライセンス。 |
| `README.md`、`README.ja.md`、`LICENSE` | 変える | 自分のプラグインのものに書き換えます。 |
| `Cargo.toml`のそのほかの所 | 変えない | SDK、ライブラリ、2つのコマンド。例外は2つです。印のある場所には、自分の依存を足せます。`rev`は、`docs/rules.ja.md`の手順で変えます。 |
| `Cargo.lock` | 手では変えない | cargoが書きます。Gitに入れておきます。 |
| `tools/` | 変えない | `cargo preview`と`cargo wasm`が動かす、小さなプログラム。 |
| `.cargo/config.toml`、`rust-toolchain.toml` | 変えない | 2つのコマンドと、Rustの版。 |
| `install.sh`、`install.ps1` | 変えない | プラグインのファイルを写すスクリプト。 |
| `.github/workflows/ci.yml` | 変えない | GitHubが、あなたのリポジトリで回す確かめ。 |
| `docs/rules.md`、`docs/rules.ja.md` | 変えない | 決まり。読むための文書です。 |
| `AGENTS.md` | 足してよい | コーディングエージェントへの指示。終わりに、自分のメモを足せます。 |

変えないファイルは、初めのほうに、そのことが書いてあります。

## コーディングエージェントと作る

`AGENTS.md`は、コーディングエージェントに、このリポジトリでの作業の仕方を伝えます。
エージェントは、どんな図形を描きたいか、利用者にどの値を変えさせたいかを、あなたに尋ねます。その後、決まりを読んで、コードを書きます。
できたものは、あなたが`cargo preview`で見ます。

## 決まり

プラグインを人に配る前に、[docs/rules.ja.md](docs/rules.ja.md)を読んでください。
描画関数が守ること、アプリが断るもの、2つのコマンドが確かめることが書いてあります。

## ライセンス

MITです。[LICENSE](LICENSE)を見てください。別のライセンスにしたいときは、自分のプラグインのものに書き換えます。
