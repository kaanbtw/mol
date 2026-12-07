#include <stdio.h>
#include <stdlib.h>
char *ft_strjoin(int size, char **strs, char *sep);

int main(void)
{
    char *a0[]={"ab", "cd", "ef"}; char *s0=ft_strjoin(3, a0, ","); printf("[%s]\n", s0); free(s0);
    char *a1[]={"ab"}; char *s1=ft_strjoin(0, a1, ","); printf("[%s]\n", s1); free(s1);
    char *a2[]={"ab", "zz"}; char *s2=ft_strjoin(1, a2, "x"); printf("[%s]\n", s2); free(s2);
    char *a3[]={"", ""}; char *s3=ft_strjoin(2, a3, "-"); printf("[%s]\n", s3); free(s3);
    char *a4[]={"a", ""}; char *s4=ft_strjoin(2, a4, ":"); printf("[%s]\n", s4); free(s4);
    char *a5[]={"w", "x", "y", "z"}; char *s5=ft_strjoin(4, a5, ""); printf("[%s]\n", s5); free(s5);
    char *a6[]={"a", "b", "c"}; char *s6=ft_strjoin(3, a6, "---"); printf("[%s]\n", s6); free(s6);
    return 0;
}
