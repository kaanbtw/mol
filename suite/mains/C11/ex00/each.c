#include <stdio.h>
void ft_foreach(int *tab, int length, void (*f)(int));
static void show(int n){ printf("%d ", n); }
int main(void){
    int a[] = {1, -2, 3};
    ft_foreach(a, 3, show);
    printf("\n");
    ft_foreach(a, 0, show);
    printf("end\n");
    return 0;
}
