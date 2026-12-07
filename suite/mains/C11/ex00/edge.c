#include <stdio.h>
void ft_foreach(int *tab, int length, void (*f)(int));
static void show(int n){ printf("%d ", n); }
int main(void){
    int a[] = {0, -5, 8};
    ft_foreach(a, 3, show);
    printf("\n");
    ft_foreach(a, 0, show);
    printf("E\n");
    return 0;
}
