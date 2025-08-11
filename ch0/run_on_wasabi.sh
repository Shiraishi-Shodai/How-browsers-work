#!/bin/bash -xe
# -e: 途中でコマンドが失敗(終了コード≠0)したら即終了
# -x: 実行する各コマンドをエコーしてトレース表示(デバッグ向き)

HOME_PATH=$PWD                                   # 現在の作業ディレクトリ
TARGET_PATH=$PWD"/build"                         # ビルド用出力ディレクトリ
OS_PATH=$TARGET_PATH"/wasabi"                    # Wasabi OS の配置先
APP_NAME="saba"                                  # ビルドするアプリ名(バイナリ名)
MAKEFILE_PATH=$HOME_PATH"/Makefile"              # 期待する Makefile の場所

# 1) build/ が無ければ作成
if [ -d $TARGET_PATH ]
then
  echo $TARGET_PATH" exists"
else
  echo $TARGET_PATH" doesn't exist"
  mkdir $TARGET_PATH
fi

# 2) Wasabi OS リポジトリを用意
#    既に build/wasabi があれば for_saba ブランチを pull
#    無ければ clone する
if [ -d $OS_PATH ]
then
  echo $OS_PATH" exists"
  echo "pulling new changes..."
  cd $OS_PATH
  git pull origin for_saba
else
  echo $OS_PATH" doesn't exist"
  echo "cloning wasabi project..."
  cd $TARGET_PATH
  git clone --branch for_saba git@github.com:hikalium/wasabi.git
fi

# 3) アプリケーションのトップディレクトリへ戻る
cd $HOME_PATH

# 4) ルートに Makefile が無ければ、テンプレートを取得してくる
if [ ! -f $MAKEFILE_PATH ]; then
  echo "downloading Makefile..."
  wget https://raw.githubusercontent.com/hikalium/wasabi/for_saba/external_app_template/Makefile
fi

# 5) ビルド実行 (Makefile の "build" ターゲット)
make build

# 6) Wasabi のスクリプトで、出来上がったバイナリをOS上で起動
$OS_PATH/scripts/run_with_app.sh ./target/x86_64-unknown-none/release/$APP_NAME
