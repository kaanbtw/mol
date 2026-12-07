#include <stdio.h>
char *ft_strcapitalize(char *s);
int main(void){
    char s[] = "salut, comment tu vas ? 42mots quarante-deux; cinquante+et+un";
    printf("%s\n", ft_strcapitalize(s));
    char t[] = "a";
    printf("%s\n", ft_strcapitalize(t));
    char u[] = "";
    printf("[%s]\n", ft_strcapitalize(u));
    return 0;
}
