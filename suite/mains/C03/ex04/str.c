#include <stdio.h>
char *ft_strstr(char *s, char *f);
int main(void){
    char *s = "abcabc";
    char *r = ft_strstr(s, "cab");
    printf("%s\n", r);
    printf("%d\n", ft_strstr(s, "") == s);
    printf("%s\n", ft_strstr(s, "zz") ? "bad" : "NULL");
    printf("%s\n", ft_strstr(s, "abcabc"));
    return 0;
}
