#include <stdio.h>
char *ft_strstr(char *s, char *f);

int main(void)
{
    { char *s="abcabc"; char *r=ft_strstr(s, "cab"); printf("%s\n", r?r:"NULL"); }
    { char *s="abcabc"; char *r=ft_strstr(s, ""); printf("%s\n", r?r:"NULL"); }
    { char *s="abcabc"; char *r=ft_strstr(s, "zz"); printf("%s\n", r?r:"NULL"); }
    { char *s="abcabc"; char *r=ft_strstr(s, "abcabc"); printf("%s\n", r?r:"NULL"); }
    { char *s="hello"; char *r=ft_strstr(s, "h"); printf("%s\n", r?r:"NULL"); }
    { char *s="hello"; char *r=ft_strstr(s, "o"); printf("%s\n", r?r:"NULL"); }
    { char *s="hello"; char *r=ft_strstr(s, "ell"); printf("%s\n", r?r:"NULL"); }
    { char *s="a"; char *r=ft_strstr(s, "aa"); printf("%s\n", r?r:"NULL"); }
    return 0;
}
