# npm への初回公開の手順（v0.2.0）

オーナー（hy0x504）が行う作業です。2 回目からは不要で、タグを push するだけで公開されます。

npm の Trusted Publishing は、**すでに存在するパッケージにしか設定できません**。そのため、先に仮の版
`0.0.0` を手動で公開し、設定をしてから、`v0.2.0` のタグで本物を公開します。

```
0. 準備の確認 → 1. 仮の版を公開 → 2. 仮の版を deprecate → 3. Trusted Publisher を設定
  → 4. 2 日以内にタグを push して、npm の公開まで終える → 5. 確認と後片付け
```

**期限:** 手順 3 の設定は、**2 日以内に最初の公開が成功しないと失効します**。タグの push だけでなく、
npm ジョブの承認と公開の完了までが 2 日以内です。手順 3 と 4 は同じ日に続けて行ってください。

**止まる目安:** 「確認」の結果が違ったら、次に進まないでください。手順 4 でタグを push するまでは、
PyPI と crates.io には何も公開されません。

## 0. 準備の確認

### environment `npm` が承認者つきで存在すること

**最初に必ず確認します。** environment がないままタグを push すると、GitHub が承認者なしの environment を
自動で作り、承認なしで npm に公開されてしまいます。

```sh
gh api repos/hy0x504/jaconv-rs/environments/npm \
  --jq '.protection_rules[] | select(.type == "required_reviewers") | .reviewers[].reviewer.login'
gh api repos/hy0x504/jaconv-rs/environments/npm/deployment-branch-policies \
  --jq '.branch_policies[] | "\(.type) \(.name)"'
```

確認:
- 1 つ目が `hy0x504` と表示する（`Not Found` や空なら、environment を作り直す）
- 2 つ目が `tag v*` と表示する

### リリースするコミット

```sh
cd ~/Projects/jaconv-rs
git switch main && git pull --ff-only
git status --short
grep -m1 '^version' Cargo.toml bindings/python/Cargo.toml bindings/node/Cargo.toml
node -p 'const p = require("./bindings/node/package.json"); `${p.version} private=${p.private}`'
grep -m1 '^## \[0' CHANGELOG.md
gh run list --branch main --limit 1
```

確認:
- `git status` が何も表示しない
- バージョンがすべて `0.2.0` で、`private=undefined`
- CHANGELOG の日付が、公開する日と合っている（違えば、先に直してマージする）
- main の最新の CI が `success`

### npm

```sh
npm --version
npm login
npm whoami
npm view jaconv-rs version
```

確認:
- npm が 11.15.0 以上（`npm trust` に必要）
- `npm whoami` が自分のアカウント名を表示する。アカウントの 2 要素認証（2FA）を有効にしておく
- `npm view` が `E404` になる（名前がまだ空いている）

## 1. 仮の版を公開する

リポジトリの外の、空のフォルダで作ります。

```sh
cd "$(mktemp -d)"
cat > package.json <<'JSON'
{
  "name": "jaconv-rs",
  "version": "0.0.0",
  "description": "Placeholder. Please use 0.2.0 or later.",
  "license": "MIT",
  "repository": {
    "type": "git",
    "url": "git+https://github.com/hy0x504/jaconv-rs.git"
  }
}
JSON
echo 'Placeholder. Please use jaconv-rs 0.2.0 or later: https://github.com/hy0x504/jaconv-rs' > README.md
npm publish --dry-run
```

確認: 名前が `jaconv-rs`、バージョンが `0.0.0`、ファイルが `README.md` と `package.json` の 2 つだけ。

```sh
npm publish --access public
npm view jaconv-rs version
```

確認: `0.0.0` と表示する（反映まで少し待つことがあります）。

**公開が拒否されたら、ここで中止します。** 既存の `jaconv` に似た名前として断られる可能性があります。
その場合は別の名前（`@hy0x504/jaconv-rs` など）の検討に戻ります。タグは push しないでください。

## 2. 仮の版を deprecate する

`0.2.0` が出るまでの間に入れた人へ、警告を表示するためです。

```sh
npm deprecate jaconv-rs@0.0.0 "Placeholder version. Please use 0.2.0 or later."
npm view jaconv-rs@0.0.0 deprecated
```

確認: 上のメッセージが表示される。バージョンは必ず `@0.0.0` と付けてください（付けないと全バージョンが
対象になります）。

## 3. Trusted Publisher を設定する

**ここから 2 日の期限が始まります。** 続けて手順 4 まで進める時間があるときに行います。

```sh
npm trust github jaconv-rs --repo hy0x504/jaconv-rs --file release.yml --env npm --allow-publish
npm trust list jaconv-rs
```

確認:
- リポジトリ `hy0x504/jaconv-rs`、ワークフロー `release.yml`、environment `npm` になっている
- `npm publish` が許可されている（`--allow-publish`。ないと、CI からの公開が拒否されます）

npm は設定の正しさを保存時には確かめません。綴りの間違いは、公開のときに初めてエラーになります。

## 4. タグを push して公開する（手順 3 から 2 日以内）

environment をもう一度確認してから、タグを push します。**ここから先は取り消せません。**

```sh
cd ~/Projects/jaconv-rs
gh api repos/hy0x504/jaconv-rs/environments/npm \
  --jq '.protection_rules[] | select(.type == "required_reviewers") | .reviewers[].reviewer.login'
git config user.email
git log -1 --format='%h %s' main
git tag -a v0.2.0 -m v0.2.0 main
git push origin v0.2.0
gh run list --workflow release --limit 1
```

確認: 承認者が `hy0x504`、メールアドレスが noreply のもの、コミットがリリースするもの。

ビルドが終わると、GitHub の Actions の画面で承認を順に求められます。

| 順番 | environment | 承認する前に見るもの |
|---|---|---|
| 1 | `pypi` | ビルドのジョブがすべて成功していること |
| 2 | `crates-io` | `publish`（PyPI）が成功していること |
| 3 | `npm` | `crates-io` が成功していること |

### うまくいかないとき

- **macOS のジョブが始まらずに失敗した:** GitHub のランナー不足です。この時点では何も公開されていません。
  失敗したジョブだけ再実行します: `gh run rerun <run の ID> --failed`
- **npm ジョブだけが失敗した:** PyPI と crates.io は公開済みなので、タグはそのままにします。設定が間違って
  いるか、2 日を過ぎて失効しています。設定を作り直し、npm ジョブだけを再実行します。

  ```sh
  npm trust list jaconv-rs                 # ID を調べる
  npm trust revoke jaconv-rs --id <ID>
  # 手順 3 の npm trust github をもう一度実行してから
  gh run rerun <run の ID> --failed
  ```

## 5. 確認と後片付け

```sh
npm view jaconv-rs version dist-tags --json
npm view jaconv-rs deprecated
npm view jaconv-rs@0.2.0 dist.attestations --json

cd "$(mktemp -d)" && npm init -y >/dev/null && npm install jaconv-rs
node -p 'require("jaconv-rs").hira2kata("ともえまみ")'
npm audit signatures
```

確認:
- `version` と `latest` が `0.2.0`
- `deprecated` が何も表示しない（警告は `0.0.0` だけに付いている）
- `dist.attestations` に provenance（来歴証明）がある
- `トモエマミ` と表示する

最後に:
- npm のパッケージの Settings → Publishing access で「Require two-factor authentication and disallow
  tokens」を選ぶ（Trusted Publishing はそのまま使えます）
- GitHub の Release を作る: `gh release create v0.2.0 --title v0.2.0 --notes-file <0.2.0 の CHANGELOG>`

## 出典

2026-12-15 に確認しました。npm の仕様は変わることがあるので、迷ったら原典を見てください。

- Trusted Publishing（2 日の期限、必要なバージョン、provenance）: <https://docs.npmjs.com/trusted-publishers>
- `npm trust`（パッケージが必要なこと、オプション）: <https://docs.npmjs.com/cli/v11/commands/npm-trust>
- `npm deprecate`: <https://docs.npmjs.com/cli/v11/commands/npm-deprecate>
