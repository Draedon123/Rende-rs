#!/bin/sh

# cd up to the project root if we're in the "scripts" directory
if [[ "$PWD" == */scripts ]]; then
  cd ../
fi

printf "\n"
printf "############################\n"
printf "Cleaning ./github_release...\n"
printf "############################\n"
printf "\n"

rm -rf ./github_release
mkdir ./github_release

printf "\n"
printf "##################################\n"
printf "Finished cleaning ./github_release\n"
printf "##################################\n"
printf "\n"

printf "\n"
printf "####################\n"
printf "Building web demo...\n"
printf "####################\n"
printf "\n"

./scripts/build_web_demo.sh release

printf "\n"
printf "##########################\n"
printf "Finished building web demo\n"
printf "##########################\n"
printf "\n"

printf "\n"
printf "#############################\n"
printf "Building native executable...\n"
printf "#############################\n"
printf "\n"

cd ./demo
cargo build -r
cd ../

printf "\n"
printf "###################################\n"
printf "Finished building native executable\n"
printf "###################################\n"
printf "\n"

printf "\n"
printf "####################################\n"
printf "Zipping & compressing native demo...\n"
printf "####################################\n"
printf "\n"

cp ./target/release/demo ./github_release/demo
chmod +x ./github_release/demo
cp -r ./demo_web/assets ./github_release/assets
cd ./github_release
touch ./demo_native.tar.gz
tar -czf "./demo_native.tar.gz" ./demo ./assets
rm ./demo
rm -rf ./assets
cd ../

printf "\n"
printf "##########################################\n"
printf "Finished zipping & compressing native demo\n"
printf "##########################################\n"
printf "\n"

printf "\n"
printf "#################################\n"
printf "Zipping & compressing web demo...\n"
printf "#################################\n"
printf "\n"

cd demo_web
touch ./demo_web.tar.gz
tar --exclude="./demo_web.tar.gz" --exclude="./node_modules" --exclude="./package.json" -czf "./demo_web.tar.gz" .
cd ../
mv ./demo_web/demo_web.tar.gz ./github_release/demo_web.tar.gz

printf "\n"
printf "#######################################\n"
printf "Finished zipping & compressing web demo\n"
printf "#######################################\n"
printf "\n"

printf "\n"
printf "##################################\n"
printf "Finished generating GitHub release\n"
printf "##################################\n"
printf "\n"
