#include <stdio.h>
unsigned int ft_strlcpy(char *d, char *s, unsigned int n);

int main(void)
{
    char d0[16]; int k0; for(k0=0;k0<16;k0++) d0[k0]='Z'; unsigned int r0=ft_strlcpy(d0, "hello", 10); printf("%u ", r0); if (10==0) printf("NOW\n"); else printf("%s\n", d0);
    char d1[16]; int k1; for(k1=0;k1<16;k1++) d1[k1]='Z'; unsigned int r1=ft_strlcpy(d1, "hello", 5); printf("%u ", r1); if (5==0) printf("NOW\n"); else printf("%s\n", d1);
    char d2[16]; int k2; for(k2=0;k2<16;k2++) d2[k2]='Z'; unsigned int r2=ft_strlcpy(d2, "hello", 1); printf("%u ", r2); if (1==0) printf("NOW\n"); else printf("%s\n", d2);
    char d3[16]; int k3; for(k3=0;k3<16;k3++) d3[k3]='Z'; unsigned int r3=ft_strlcpy(d3, "hello", 0); printf("%u ", r3); if (0==0) printf("NOW\n"); else printf("%s\n", d3);
    char d4[16]; int k4; for(k4=0;k4<16;k4++) d4[k4]='Z'; unsigned int r4=ft_strlcpy(d4, "ab", 2); printf("%u ", r4); if (2==0) printf("NOW\n"); else printf("%s\n", d4);
    char d5[16]; int k5; for(k5=0;k5<16;k5++) d5[k5]='Z'; unsigned int r5=ft_strlcpy(d5, "", 4); printf("%u ", r5); if (4==0) printf("NOW\n"); else printf("%s\n", d5);
    char d6[16]; int k6; for(k6=0;k6<16;k6++) d6[k6]='Z'; unsigned int r6=ft_strlcpy(d6, "xyz", 3); printf("%u ", r6); if (3==0) printf("NOW\n"); else printf("%s\n", d6);
    return 0;
}
