#!/bin/sh

walk_dir () {
    for pathname in "$1"/*; do
        if [ -d "$pathname" ]; then
            walk_dir "$pathname"
        elif [ -e "$pathname" ]; then
            TZ=`python3 -c "with open('$pathname', 'rb') as f: print(f.readlines()[-1].decode('ASCII').strip('\n'))"`
            if [ "$?" -eq "0" ]; then
                echo "$pathname\t$TZ" >> tzdb.txt
            fi
        fi
    done
}

TZ_SRC=./tz

if [ -e "$TZ_SRC" ]; then
    echo "Using TZ source directory $TZ_SRC"
else
    echo "Unable to locate TZ source directory: $TZ_SRC"
    exit 1
fi

echo "Building TZ database..."
cd $TZ_SRC
make
mkdir INSTALL
make TOPDIR=./INSTALL install

echo "Generating tzdb.txt..."
cd INSTALL/usr/share/zoneinfo
rm -f tzdb.txt
touch tzdb.txt
walk_dir "."
mv tzdb.txt ../../../../../etc_data
