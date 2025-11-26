#!/bin/sh

ex1(){
	echo path/to/file.txt |
		./path-filter-cel \
			--name path \
			--expr 'path.ext == "txt"'
}

ex2(){
	echo path/to/file.txt |
		./path-filter-cel \
			--name path \
			--expr 'path.basename == "file.txt"'
}

ex3(){
    echo "path/to/another/file.log" |
        ./path-filter-cel \
            --name p \
            --expr 'p.parent == "path/to/another"'
}

ex4(){
    echo "data.csv" |
        ./path-filter-cel \
            --name item \
            --expr 'item.file_stem == "data" && item.ext == "csv"'
}

ex5(){
    echo "no_extension_file" |
        ./path-filter-cel \
            --name f \
            --expr 'f.ext == ""'
}

ex6(){
    ls -1 |
        ./path-filter-cel \
            --name item \
            --expr 'item.ext == "toml"'
}

ex7(){
    echo "path/to/file.txt" |
        ./path-filter-cel \
            --name path \
            --expr 'path.ext =='
}

ex8(){
    printf "file.txt\nimage.JPG\ndocument.TXT\narchive.zip\n" |
        ./path-filter-cel \
            --name item \
            --expr 'item.ext.matches("(?i)txt")'
}

echo "Running ex1"
ex1
echo ""

echo "Running ex2"
ex2
echo ""

echo "Running ex3 (filter by parent)"
ex3
echo ""

echo "Running ex4 (filter by stem and extension)"
ex4
echo ""

echo "Running ex5 (filter by no extension)"
ex5
echo ""

echo "Running ex6 (filter ls)"
ex6
echo ""

# ex7 is expected to fail with a CEL compilation error.
# This demonstrates the application's error handling for invalid expressions.
echo "Running ex7 (invalid CEL expression - EXPECTED TO FAIL)"
ex7
echo ""

echo "Running ex8 (case-insensitive extension match)"
ex8
echo ""
