#include <stdio.h>
#include <stdlib.h>
int *ft_range(int min, int max);

int main(void)
{
    int *p0=ft_range(0, 3); if(!p0) printf("NULL\n"); else { int k; int n=3-(0); for(k=0;k<n;k++) printf("%d%s", p0[k], k+1<n?" ":"\n"); free(p0); }
    int *p1=ft_range(-2, 2); if(!p1) printf("NULL\n"); else { int k; int n=2-(-2); for(k=0;k<n;k++) printf("%d%s", p1[k], k+1<n?" ":"\n"); free(p1); }
    int *p2=ft_range(5, 5); if(!p2) printf("NULL\n"); else { int k; int n=5-(5); for(k=0;k<n;k++) printf("%d%s", p2[k], k+1<n?" ":"\n"); free(p2); }
    int *p3=ft_range(3, 1); if(!p3) printf("NULL\n"); else { int k; int n=1-(3); for(k=0;k<n;k++) printf("%d%s", p3[k], k+1<n?" ":"\n"); free(p3); }
    int *p4=ft_range(-1, 0); if(!p4) printf("NULL\n"); else { int k; int n=0-(-1); for(k=0;k<n;k++) printf("%d%s", p4[k], k+1<n?" ":"\n"); free(p4); }
    int *p5=ft_range(0, 1); if(!p5) printf("NULL\n"); else { int k; int n=1-(0); for(k=0;k<n;k++) printf("%d%s", p5[k], k+1<n?" ":"\n"); free(p5); }
    int *p6=ft_range(-5, -1); if(!p6) printf("NULL\n"); else { int k; int n=-1-(-5); for(k=0;k<n;k++) printf("%d%s", p6[k], k+1<n?" ":"\n"); free(p6); }
    int *p7=ft_range(10, 10); if(!p7) printf("NULL\n"); else { int k; int n=10-(10); for(k=0;k<n;k++) printf("%d%s", p7[k], k+1<n?" ":"\n"); free(p7); }
    int *p8=ft_range(2, 8); if(!p8) printf("NULL\n"); else { int k; int n=8-(2); for(k=0;k<n;k++) printf("%d%s", p8[k], k+1<n?" ":"\n"); free(p8); }
    return 0;
}
