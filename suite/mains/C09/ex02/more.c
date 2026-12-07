#include <stdio.h>
#include <stdlib.h>
char **ft_split(char *s, char *cs);

int main(void)
{
    { char **p=ft_split("a,b,,c", ","); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split("", ","); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split("abc", ""); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split(",,a,", ","); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split("  x  y ", " "); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split("a b\tc", " \t"); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split("...", "."); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split("a", ","); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split(",", ","); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split("aa--bb--", "-"); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split("xyz", "xyz"); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    { char **p=ft_split(" hello ", " "); int k=0; while(p[k]){ if(k) printf("|"); printf("%s", p[k]); free(p[k]); k++; } printf("#%d\n", k); free(p); }
    return 0;
}
