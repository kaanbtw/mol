#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

t_list *ft_list_last(t_list *begin);
int main(void){
    t_list *a = mk("only", 0);
    t_list *b = mk("a", mk("b", mk("c", 0)));
    printf("%s\n%s\n", (char *)ft_list_last(a)->data, (char *)ft_list_last(b)->data);
    fr(a); fr(b);
    return 0;
}
