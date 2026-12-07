void ft_putstr_non_printable(char *s);
int main(void){
    char s[4];
    s[0] = 'a'; s[1] = 10; s[2] = 127; s[3] = 0;
    ft_putstr_non_printable(s);
    ft_putstr_non_printable("");
    return 0;
}
