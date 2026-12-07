#include <stdio.h>
char *ft_strupcase(char *s);

int main(void)
{
    char s0[]=""; printf("%s\n", ft_strupcase(s0));
    char s1[]="abc"; printf("%s\n", ft_strupcase(s1));
    char s2[]="ABC"; printf("%s\n", ft_strupcase(s2));
    char s3[]="aBc"; printf("%s\n", ft_strupcase(s3));
    char s4[]="42"; printf("%s\n", ft_strupcase(s4));
    char s5[]="a b"; printf("%s\n", ft_strupcase(s5));
    char s6[]="xyz!"; printf("%s\n", ft_strupcase(s6));
    return 0;
}
