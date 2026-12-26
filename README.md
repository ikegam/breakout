# BREAKOUT

ブラウザで遊べる3Dブロック崩し。

**▶ https://ikegam.github.io/breakout/**

- ← → / A D / マウス（タッチ）でパドルを移動
- Space / クリック（タップ）でボールを発射
- ? で操作説明、M でサウンドのオン・オフ

three.js 0.180 (MIT) を同梱した単一の HTML ファイルです。

## しくみ

- `engine/` ゲームエンジン（Rust）。当たり判定、檻、アイテム、得点、火花の動きまでを受け持ち、WebAssembly にコンパイルされる
- 画面側の JavaScript は、入力をエンジンに渡し、結果を three.js で描いて音を鳴らすだけ
- `build.py` がエンジンをコンパイルし、`~/Games/vibes/breakout/index.html` に埋め込んだうえで `index.html` を作る

```sh
rustup target add wasm32-unknown-unknown   # 初回だけ
(cd engine && cargo test)
python3 build.py
```
