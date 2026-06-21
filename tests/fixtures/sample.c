#include <stdio.h>

int calculate(int a, int b);

struct Data {
    int id;
    char name[64];
};

void process(void) {
    printf("processing\n");
}

int main(void) {
    process();
    return 0;
}
