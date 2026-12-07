#include <stdio.h>
void ft_sort_int_tab(int *tab, int size);
int main(void){
    int a[]={3,-1,3,0,2}; int i=0; ft_sort_int_tab(a,5);
    while(i<5){printf("%d,", a[i]); i++;}
    printf("\n");
    ft_sort_int_tab(a,0);
    return 0;
}
