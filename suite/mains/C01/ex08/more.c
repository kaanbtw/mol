#include <stdio.h>
void ft_sort_int_tab(int *tab, int size);

int main(void)
{
    int t0[]={1}; ft_sort_int_tab(t0, 1); for (int k=0;k<1;k++) printf("%d%s", t0[k], k+1<1?",":"\n");
    int t1[]={2,1}; ft_sort_int_tab(t1, 2); for (int k=0;k<2;k++) printf("%d%s", t1[k], k+1<2?",":"\n");
    int t2[]={3,3,3}; ft_sort_int_tab(t2, 3); for (int k=0;k<3;k++) printf("%d%s", t2[k], k+1<3?",":"\n");
    int t3[]={5,4,3,2,1}; ft_sort_int_tab(t3, 5); for (int k=0;k<5;k++) printf("%d%s", t3[k], k+1<5?",":"\n");
    int t4[]={0,-1,-2}; ft_sort_int_tab(t4, 3); for (int k=0;k<3;k++) printf("%d%s", t4[k], k+1<3?",":"\n");
    int t5[]={-5,0,5,-5}; ft_sort_int_tab(t5, 4); for (int k=0;k<4;k++) printf("%d%s", t5[k], k+1<4?",":"\n");
    int t6[]={9,8,7,6,5,4,3,2,1,0}; ft_sort_int_tab(t6, 10); for (int k=0;k<10;k++) printf("%d%s", t6[k], k+1<10?",":"\n");
    return 0;
}
