#include <stdio.h>
#include <stdlib.h>

// mallocs some data (heap)
// put the value at that address on the heap
int* create_heap_integer(int value) {
    int *ptr = (int*)malloc(sizeof(int));
    *ptr = value;

    return ptr;
}

int main() {
    int *my_number = create_heap_integer(42);

    printf("Value stored on the heap: %d\n", *my_number);

    return 0;
}