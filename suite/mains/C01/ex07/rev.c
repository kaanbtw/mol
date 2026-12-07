#include <stdio.h>
void ft_rev_int_tab(int *tab, int size);
int main(void){
    int a[]={1,2,3,4,5}; int i=0; ft_rev_int_tab(a,5);
    while(i<5){printf("%d", a[i]); i++;}
    printf("\n");
    ft_rev_int_tab(a,0); printf("ok\n");
    ft_rev_int_tab(a,1); printf("%d\n", a[0]);
    return 0;
}
