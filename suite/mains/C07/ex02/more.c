#include <stdio.h>
#include <stdlib.h>
int ft_ultimate_range(int **r, int min, int max);

int main(void)
{
    int *p0=0; int n0=ft_ultimate_range(&p0, 0, 3); printf("%d ", n0); if(!p0) printf("NULL\n"); else { int k; for(k=0;k<n0;k++) printf("%d%s", p0[k], k+1<n0?" ":"\n"); free(p0); }
    int *p1=0; int n1=ft_ultimate_range(&p1, -2, 2); printf("%d ", n1); if(!p1) printf("NULL\n"); else { int k; for(k=0;k<n1;k++) printf("%d%s", p1[k], k+1<n1?" ":"\n"); free(p1); }
    int *p2=0; int n2=ft_ultimate_range(&p2, 5, 5); printf("%d ", n2); if(!p2) printf("NULL\n"); else { int k; for(k=0;k<n2;k++) printf("%d%s", p2[k], k+1<n2?" ":"\n"); free(p2); }
    int *p3=0; int n3=ft_ultimate_range(&p3, 3, 1); printf("%d ", n3); if(!p3) printf("NULL\n"); else { int k; for(k=0;k<n3;k++) printf("%d%s", p3[k], k+1<n3?" ":"\n"); free(p3); }
    int *p4=0; int n4=ft_ultimate_range(&p4, -1, 0); printf("%d ", n4); if(!p4) printf("NULL\n"); else { int k; for(k=0;k<n4;k++) printf("%d%s", p4[k], k+1<n4?" ":"\n"); free(p4); }
    int *p5=0; int n5=ft_ultimate_range(&p5, 0, 1); printf("%d ", n5); if(!p5) printf("NULL\n"); else { int k; for(k=0;k<n5;k++) printf("%d%s", p5[k], k+1<n5?" ":"\n"); free(p5); }
    int *p6=0; int n6=ft_ultimate_range(&p6, -5, -1); printf("%d ", n6); if(!p6) printf("NULL\n"); else { int k; for(k=0;k<n6;k++) printf("%d%s", p6[k], k+1<n6?" ":"\n"); free(p6); }
    int *p7=0; int n7=ft_ultimate_range(&p7, 10, 10); printf("%d ", n7); if(!p7) printf("NULL\n"); else { int k; for(k=0;k<n7;k++) printf("%d%s", p7[k], k+1<n7?" ":"\n"); free(p7); }
    int *p8=0; int n8=ft_ultimate_range(&p8, 2, 8); printf("%d ", n8); if(!p8) printf("NULL\n"); else { int k; for(k=0;k<n8;k++) printf("%d%s", p8[k], k+1<n8?" ":"\n"); free(p8); }
    return 0;
}
