#include <stdio.h>
char *ft_strcapitalize(char *s);

int main(void)
{
    char s0[]=""; printf("%s\n", ft_strcapitalize(s0));
    char s1[]="hello"; printf("%s\n", ft_strcapitalize(s1));
    char s2[]="HELLO"; printf("%s\n", ft_strcapitalize(s2));
    char s3[]="hELLo"; printf("%s\n", ft_strcapitalize(s3));
    char s4[]="42mots"; printf("%s\n", ft_strcapitalize(s4));
    char s5[]="a+b"; printf("%s\n", ft_strcapitalize(s5));
    char s6[]=" salut"; printf("%s\n", ft_strcapitalize(s6));
    char s7[]="a  b"; printf("%s\n", ft_strcapitalize(s7));
    char s8[]="9a"; printf("%s\n", ft_strcapitalize(s8));
    return 0;
}
