#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

t_list *ft_list_at(t_list *begin, unsigned int nbr);
int main(void){
    t_list *h = mk("a", mk("b", mk("c", 0)));
    printf("%s\n%s\n%d\n%d\n", (char *)ft_list_at(h, 0)->data, (char *)ft_list_at(h, 2)->data, ft_list_at(h, 3) == 0, ft_list_at(0, 0) == 0);
    fr(h);
    return 0;
}
