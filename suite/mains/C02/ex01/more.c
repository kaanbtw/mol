#include <stdio.h>
char *ft_strncpy(char *d, char *s, unsigned int n);

int main(void)
{
    char d0[16]; int k0; for(k0=0;k0<16;k0++) d0[k0]='X'; ft_strncpy(d0, "hi", 5); printf("5:"); for(k0=0;k0<5;k0++) printf("%c", d0[k0] ? d0[k0] : '.'); printf("\n");
    char d1[16]; int k1; for(k1=0;k1<16;k1++) d1[k1]='X'; ft_strncpy(d1, "hello", 2); printf("2:"); for(k1=0;k1<2;k1++) printf("%c", d1[k1] ? d1[k1] : '.'); printf("\n");
    char d2[16]; int k2; for(k2=0;k2<16;k2++) d2[k2]='X'; ft_strncpy(d2, "hello", 5); printf("5:"); for(k2=0;k2<5;k2++) printf("%c", d2[k2] ? d2[k2] : '.'); printf("\n");
    char d3[16]; int k3; for(k3=0;k3<16;k3++) d3[k3]='X'; ft_strncpy(d3, "ab", 0); printf("0:"); for(k3=0;k3<0;k3++) printf("%c", d3[k3] ? d3[k3] : '.'); printf("\n");
    char d4[16]; int k4; for(k4=0;k4<16;k4++) d4[k4]='X'; ft_strncpy(d4, "abc", 1); printf("1:"); for(k4=0;k4<1;k4++) printf("%c", d4[k4] ? d4[k4] : '.'); printf("\n");
    char d5[16]; int k5; for(k5=0;k5<16;k5++) d5[k5]='X'; ft_strncpy(d5, "", 3); printf("3:"); for(k5=0;k5<3;k5++) printf("%c", d5[k5] ? d5[k5] : '.'); printf("\n");
    char d6[16]; int k6; for(k6=0;k6<16;k6++) d6[k6]='X'; ft_strncpy(d6, "xyz", 8); printf("8:"); for(k6=0;k6<8;k6++) printf("%c", d6[k6] ? d6[k6] : '.'); printf("\n");
    return 0;
}
