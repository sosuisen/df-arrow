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

1. テンプレートを、描画関数の名前のフォルダーにクローンします。`<name>`の所に、その名前を書きます。

   ```
   git clone https://github.com/sosuisen/drawing-function-template.git <name>
   cd <name>
   ```

   次に、テンプレートのリモートの名前を、`template`にします。

   ```
   git remote rename origin template
   ```

   GitHubで、自分の描画関数のための、新しい空のリポジトリを作ります。READMEも、`.gitignore`も、ライセンスも足さないでください。コミットが1つもないリポジトリにします。
   そこへpushします。`<url>`の所に、そのURLを書きます。

   ```
   git remote add origin <url>
   git push -u origin main
   ```

   GitHubの**Use this template**のボタンでは、始めないでください。フォークもしないでください。
   ボタンで作ったリポジトリは、テンプレートと履歴を共有しません。そのため、テンプレートの更新を初めてマージするときに、中身の違うすべてのファイルで衝突が起きます。
   1つのアカウントは、同じリポジトリを1回しかフォークできません。フォークでは、描画関数を1つしか作れません。
   クローンなら、履歴が残ります。後の変更の受け取り方は、「テンプレートの更新を取り込む」にあります。

2. 見本のプレビューを開きます。

   ```
   cargo preview
   ```

   窓が開きます。右に入力欄が、左に絵が出ます。
   値を変えると、絵が描き直されます。
   数のフィールドのラベルの横には、その範囲が出ます。
   絵のまわりの線は、絵の枠です。「Stretch to the window」を押して、窓の形を変えてみてください。
   「Keep the ratio」では、プレビューは、描画関数に枠の大きさを渡しません。「Stretch to the window」では、絵を描く範囲の大きさを、枠の大きさとして渡します。
   見本の星は、枠が変わっても、線の太さが変わりません。

3. `src/lib.rs`を、自分の描画関数に書き換えます。見るには、プレビューを閉じて、もう一度`cargo preview`を実行します。
4. `Cargo.toml`の`[package]`の部分を書き換えます。名前、版、作者、ライセンスです。
5. プラグインのファイルを作ります。

   ```
   cargo wasm
   ```

   `dist/<名前>.wasm`を作り、アプリが動かすのと同じ方法で確かめます。
   初期値を、4つの枠の大きさでも描きます。1×1、16384×1、1×16384、16384×16384です。どれか1つが失敗すると、`cargo wasm`は失敗します。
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

## 枠の大きさ

アプリでは、図形は枠を持ちます。利用者は、ハンドルで枠の大きさを変えます。
アプリは、描画関数のSVGを、枠いっぱいに伸び縮みさせます。縦横の比は、保ちません。

アプリは、描画関数に、枠の大きさを渡します。そのため、枠に合わせて描けます。

```rust
impl Draw for Star {
    // 枠がないとき。大きさと形は、自分で決めます。
    fn draw(&self) -> Result<String, Invalid> { ... }

    // 省けます。省くと、アプリは、drawのSVGを伸び縮みさせます。
    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> { ... }
}
```

- `frame.width()`と`frame.height()`は、1から16384までの`f64`の数です。単位は、台紙のピクセルです。小数を持つことがあります。
- `frame.aspect_ratio()`は、幅を高さで割った値です。
- 枠と同じ大きさのSVGを返すと、線の太さが保たれます。枠と同じ比のSVGを返すと、丸は丸のまま描かれます。
- 1から16384までのどの枠の大きさでも、描けるようにします。枠の大きさを理由に、エラーを返してはいけません。

アプリが描画関数を呼ぶのは、次のときです。

- 利用者が図形を追加すると、2回呼びます。初めに、枠なしで`draw`を呼びます。アプリは、このSVGから枠を作ります。次に、その枠の大きさで`draw_in_frame`を呼びます。
- 利用者が値を変えると、今の枠の大きさで`draw_in_frame`を呼びます。
- 利用者がリサイズのハンドルを離し、枠の大きさが変わっていると、新しい大きさで`draw_in_frame`を1回呼びます。

枠の大きさの決まりは、すべて[docs/rules.ja.md](docs/rules.ja.md)にあります。

## コーディングエージェントと作る

`AGENTS.md`は、コーディングエージェントに、このリポジトリでの作業の仕方を伝えます。
エージェントは、どんな図形を描きたいか、利用者にどの値を変えさせたいかを、あなたに尋ねます。その後、決まりを読んで、コードを書きます。`README.md`と`README.ja.md`も、あなたの描画関数の仕様として書き直します。何を描くか、フィールドごとのラベル、範囲、既定値、意味、枠の大きさで絵がどう変わるかです。
できたものは、あなたが`cargo preview`で見ます。

## 決まり

プラグインを人に配る前に、[docs/rules.ja.md](docs/rules.ja.md)を読んでください。
描画関数が守ること、アプリが断るもの、2つのコマンドが確かめることが書いてあります。

## テンプレートの更新を取り込む

テンプレートは、描画関数のAPIや決まりが変わると、変わります。
いちばん大事なのは、`Cargo.toml`の、SDKの`rev`です。古いSDKでビルドしたプラグインは、新しいアプリで読み込めないことがあります。
そのため、ときどき、テンプレートの更新を取り込みます。

### だれのファイルか

マージでは、ファイルが衝突することがあります。どちらの版を取るかは、次の表のとおりです。

| ファイル | だれのものか | 衝突したとき |
| --- | --- | --- |
| `docs/rules.md`、`docs/rules.ja.md` | テンプレート | テンプレートの版を取ります。 |
| `AGENTS.md` | テンプレート | テンプレートの版を取ります。自分のメモがあったときは、その後で、終わりに書き直します。 |
| `.github/workflows/ci.yml` | テンプレート | テンプレートの版を取ります。 |
| `tools/`、`.cargo/config.toml`、`rust-toolchain.toml` | テンプレート | テンプレートの版を取ります。 |
| `install.sh`、`install.ps1`、`.gitignore` | テンプレート | テンプレートの版を取ります。 |
| `src/` | あなた | 自分の版を残します。 |
| `README.md`、`README.ja.md` | あなた | 自分の版を残します。 |
| `LICENSE` | あなた | 自分の版を残します。 |
| `Cargo.toml` | 両方 | 手で直します。自分の`[package]`の部分と、印のある場所に足した自分の依存を残します。そのほかは、3つの`rev`も含めて、テンプレートから取ります。 |
| `Cargo.lock` | cargo | 手ではマージしません。どちらかの版を取り、`cargo check`を実行します。cargoが書き直します。 |

マージでは、`--theirs`がテンプレート、`--ours`が自分のリポジトリです。

```
git checkout --theirs <file>    # テンプレートの版を取る
git checkout --ours <file>      # 自分の版を残す
git add <file>
```

### `git clone`で始めたリポジトリ

リポジトリは、テンプレートと履歴を共有しています。先に、自分の変更をコミットします。

```
git fetch template
git merge template/main
```

ほとんどのファイルは、そのままマージされます。
`src/lib.rs`かREADMEのファイルが衝突したときは、テンプレートが見本を変えています。自分の版を残します。
そのほかの衝突は、表のとおりに解決します。その後、ファイルごとに`git add`を実行し、`git commit`を実行します。

マージの後に、確かめを実行します。CIと同じ確かめです。

```
cargo fmt --check
cargo clippy --all-targets --features preview,wasm -- -D warnings
cargo test
cargo build --features preview --bin drawing-function-preview
cargo wasm
```

更新の後にビルドか`cargo wasm`が失敗するときは、APIが変わっています。[docs/rules.ja.md](docs/rules.ja.md)の変わった所を読んで、描画関数を直します。

### 「Use this template」のボタンで始めたリポジトリ

リポジトリは、テンプレートと履歴を共有していません。次の手順が、1回だけ要ります。

```
git remote add template https://github.com/sosuisen/drawing-function-template.git
git fetch template
git merge --allow-unrelated-histories template/main
```

この最初のマージは、2つの側で中身の違うすべてのファイルで、衝突を知らせます。
テンプレートだけが変えたファイルでも、同じです。Gitには、どちらが変えたのかが分かりません。
すべての衝突を、表のとおりに解決します。`Cargo.toml`は、手で直します。その後、ファイルごとに`git add`を実行し、`git commit`を実行して、上の確かめを実行します。

2回目からは、クローンで始めたリポジトリの手順で取り込めます。

## ライセンス

MITです。[LICENSE](LICENSE)を見てください。別のライセンスにしたいときは、自分のプラグインのものに書き換えます。
