#!/bin/sh

curl https://raw.githubusercontent.com/unicode-org/cldr/main/common/supplemental/windowsZones.xml > etc_data/windowsZones.xml
git submodule update --init
cd tz && git checkout main && git pull && 
cd ..

./gen_tz_var_map.sh
